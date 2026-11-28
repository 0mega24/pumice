//! Restricted mode: the root-owned policy files and the profile of one invocation.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use nix::fcntl::OFlag;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::Invocation;
use crate::shell::{Options, json_error, position};
use crate::sys;

/// What one profile permits. A key that the file does not give has the strictest value.
#[derive(Debug, Default)]
#[expect(clippy::struct_excessive_bools, reason = "one field for each key of the policy")]
struct Profile {
    name: String,
    matches: Option<Rule>,
    interactive: bool,
    commands: Vec<(PathBuf, Vec<String>)>,
    pipes: bool,
    read: Vec<PathBuf>,
    write: Vec<PathBuf>,
    keep: Vec<String>,
    set: Vec<(String, String)>,
    landlock: Landlock,
    seccomp: String,
    net: bool,
    shared_tmp: bool,
}

/// The `match` keys of a profile: all that are given must hold.
#[derive(Debug, Default)]
struct Rule {
    user: Option<Vec<String>>,
    group: Option<Vec<String>>,
    ssh: Option<bool>,
    tty: Option<bool>,
    ssh_command: Option<bool>,
}

#[derive(Debug, Default)]
enum Landlock {
    #[default]
    Required,
    BestEffort,
    Off,
}

/// The byte offset in a file where a check failed, and the check.
type Bad = (usize, &'static str);

type Value<'a> = Spanned<DeValue<'a>>;

/// Puts the shell into restricted mode when `shell_name` or the options ask for it. `reads_stdin`:
/// the command line gives no command and no script. The error is the exit status of a refusal.
pub(crate) fn enter(
    shell_name: &OsStr,
    inv: &Invocation<'_>,
    options: &mut Options,
    reads_stdin: bool,
) -> Result<(), u8> {
    let base = shell_name.as_bytes().rsplit(|&b| b == b'/').next().unwrap_or_default();
    // A login shell has a `-` before its name.
    let base = base.strip_prefix(b"-").unwrap_or(base);
    let named = base.strip_prefix(b"rpsh-");
    if !(inv.restricted || inv.profile.is_some() || named.is_some() || base == b"rpsh") {
        return Ok(());
    }
    let usable = select(inv.profile.or(named)).and_then(|profile| {
        // With no command and no script, the shell reads commands from standard input.
        if profile.interactive || !(options.interactive || reads_stdin) {
            Ok(())
        } else {
            Err(format!("profile `{}` is not interactive", profile.name))
        }
    });
    usable.map_err(|reason| refuse(&reason))?;
    // No file of the user is read.
    (options.restricted, options.pure) = (true, true);
    Ok(())
}

/// The profile `name`, or without a name the first one whose `match` holds. All policy files are
/// checked first. The error is the reason of the refusal.
fn select(name: Option<&[u8]>) -> Result<Profile, String> {
    let mut profiles = load()?.into_iter();
    if let Some(name) = name {
        let missing = || format!("no profile `{}`", String::from_utf8_lossy(name));
        return profiles.find(|profile| profile.name.as_bytes() == name).ok_or_else(missing);
    }
    let (user, groups) =
        sys::real_user().map_err(|err| format!("user database: {}", sys::error_text(&err)))?;
    let holds = |rule: &Rule| rule.holds(user.as_ref(), &groups);
    let found = profiles.find(|profile| profile.matches.as_ref().is_some_and(holds));
    found.ok_or_else(|| "no profile matches".to_owned())
}

/// Says why the shell does not start in restricted mode. Gives the exit status.
fn refuse(reason: &str) -> u8 {
    if !json_error("restricted", (0, 0), "", 1, reason) {
        // A message that can not be written has nowhere else to go.
        drop(writeln!(io::stderr(), "psh: restricted: {reason}"));
    }
    1
}

impl Rule {
    fn holds(&self, user: Option<&String>, groups: &[String]) -> bool {
        let is = |wanted: Option<bool>, found: bool| wanted.is_none_or(|wanted| wanted == found);
        let set = |name| std::env::var_os(name).is_some();
        self.user.as_ref().is_none_or(|names| user.is_some_and(|user| names.contains(user)))
            && self.group.as_ref().is_none_or(|names| names.iter().any(|n| groups.contains(n)))
            && is(self.ssh, set("SSH_CONNECTION"))
            && is(self.tty, sys::is_tty(0))
            && is(self.ssh_command, set("SSH_ORIGINAL_COMMAND"))
    }
}

/// The folder of the policy, and the user that must own it and its files.
fn location() -> (PathBuf, u32) {
    // For tests only: a release build must have no way to another policy.
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("PSH_TEST_POLICY_ROOT") {
        let [user, _] = sys::user_ids();
        return (root.into(), user);
    }
    ("/etc/pumice".into(), 0)
}

/// The profiles of all policy files, in the order of selection.
fn load() -> Result<Vec<Profile>, String> {
    let (root, owner) = location();
    let none = || format!("{}: no policy file", root.display());
    open(&root, owner, true)?.ok_or_else(none)?;
    let mut files = vec![root.join("restricted.toml")];
    let folder = root.join("restricted.d");
    // Only the owner can change the names in a folder that passed the check.
    if open(&folder, owner, true)?.is_some() {
        let listed = fs::read_dir(&folder)
            .and_then(|dir| dir.map(|entry| Ok(entry?.path())).collect::<io::Result<Vec<_>>>());
        let mut listed = listed.map_err(|err| failed(&folder, &err))?;
        listed.retain(|path| path.as_os_str().as_bytes().ends_with(b".toml"));
        listed.sort();
        files.append(&mut listed);
    }
    let mut profiles = Vec::new();
    let mut found = false;
    for file in files {
        found |= add(&file, owner, &mut profiles)?;
    }
    if found { Ok(profiles) } else { Err(none()) }
}

fn failed(path: &Path, err: &io::Error) -> String {
    format!("{}: {}", path.display(), sys::error_text(err))
}

/// Opens `path` and checks it on the open descriptor, so that the file that is checked is the one
/// that is read. `None` when it does not exist.
fn open(path: &Path, owner: u32, folder: bool) -> Result<Option<fs::File>, String> {
    let refused = |check: &str| Err(format!("{}: {check}", path.display()));
    // The open of a pipe must not wait for a writer.
    let flags = OFlag::O_NOFOLLOW.union(OFlag::O_NONBLOCK).bits();
    let opened = OpenOptions::new().read(true).custom_flags(flags).open(path);
    let (file, meta) = match opened.and_then(|file| file.metadata().map(|meta| (file, meta))) {
        Ok(checked) => checked,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) if path.is_symlink() => return refused("a symbolic link"),
        Err(err) => return Err(failed(path, &err)),
    };
    let (kind, wrong) = if folder {
        (meta.is_dir(), "not a folder")
    } else {
        (meta.is_file(), "not a regular file")
    };
    if !kind {
        refused(wrong)
    } else if meta.uid() != owner {
        refused(&format!("not owned by user {owner}"))
    } else if meta.mode() & 0o022 != 0 {
        refused("writable by group or others")
    } else {
        Ok(Some(file))
    }
}

/// Adds the profiles of the file `path`; false when it does not exist. An error never holds text of
/// the file.
fn add(path: &Path, owner: u32, profiles: &mut Vec<Profile>) -> Result<bool, String> {
    let Some(mut file) = open(path, owner, false)? else { return Ok(false) };
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|err| failed(path, &err))?;
    parse(&text, profiles).map_err(|(at, check)| {
        format!("{}: line {}: {check}", path.display(), position(&text, at).0)
    })?;
    Ok(true)
}

/// Adds the profiles of the text of one file, in the order of the text.
fn parse(text: &str, profiles: &mut Vec<Profile>) -> Result<(), Bad> {
    let root = DeTable::parse(text)
        .map_err(|err| (err.span().map_or(0, |span| span.start), "not valid TOML"))?;
    for (key, value) in root.get_ref() {
        if key.get_ref() != "profile" {
            return Err((key.span().start, "unknown key"));
        }
        let mut named: Vec<_> =
            want(value, value.get_ref().as_table(), "not a table")?.iter().collect();
        named.sort_by_key(|(name, _)| name.span().start);
        for (name, table) in named {
            if profiles.iter().any(|profile| profile.name == *name.get_ref()) {
                return Err((name.span().start, "profile defined twice"));
            }
            profiles.push(profile(name.get_ref(), table)?);
        }
    }
    Ok(())
}

fn profile(name: &str, value: &Value<'_>) -> Result<Profile, Bad> {
    let mut out =
        Profile { name: name.to_owned(), seccomp: "default".to_owned(), ..Profile::default() };
    fields(value, |key, value| {
        match key {
            "match" => out.matches = Some(rule(value)?),
            "interactive" => out.interactive = boolean(value)?,
            "commands" => out.commands = list(value, command)?,
            "pipes" => out.pipes = boolean(value)?,
            "paths" => fields(value, |access, paths| {
                match access {
                    "read" => out.read = list(paths, absolute)?,
                    "write" => out.write = list(paths, absolute)?,
                    _ => return Ok(false),
                }
                Ok(true)
            })?,
            "env" => fields(value, |part, given| {
                match part {
                    "keep" => out.keep = list(given, string)?,
                    "set" => fields(given, |variable, text| {
                        out.set.push((variable.to_owned(), string(text)?));
                        Ok(true)
                    })?,
                    _ => return Ok(false),
                }
                Ok(true)
            })?,
            "layers" => fields(value, |layer, setting| {
                match layer {
                    "landlock" => {
                        out.landlock = match string(setting)?.as_str() {
                            "off" => Landlock::Off,
                            "best-effort" => Landlock::BestEffort,
                            "required" => Landlock::Required,
                            _ => {
                                let check = "not off, best-effort or required";
                                return Err((setting.span().start, check));
                            }
                        }
                    }
                    "seccomp" => out.seccomp = string(setting)?,
                    "net" => out.net = boolean(setting)?,
                    "tmp" => {
                        out.shared_tmp = match string(setting)?.as_str() {
                            "private" => false,
                            "shared" => true,
                            _ => return Err((setting.span().start, "not private or shared")),
                        }
                    }
                    _ => return Ok(false),
                }
                Ok(true)
            })?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    Ok(out)
}

fn rule(value: &Value<'_>) -> Result<Rule, Bad> {
    let mut rule = Rule::default();
    fields(value, |key, value| {
        match key {
            "user" => rule.user = Some(list(value, string)?),
            "group" => rule.group = Some(list(value, string)?),
            "ssh" => rule.ssh = Some(boolean(value)?),
            "tty" => rule.tty = Some(boolean(value)?),
            "ssh_command" => rule.ssh_command = Some(boolean(value)?),
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    Ok(rule)
}

fn command(value: &Value<'_>) -> Result<(PathBuf, Vec<String>), Bad> {
    let (mut path, mut args) = (None, Vec::new());
    fields(value, |key, value| {
        match key {
            "path" => path = Some(absolute(value)?),
            "args" => args = list(value, string)?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    Ok((want(value, path, "no `path`")?, args))
}

/// Calls `set` for each key of the table `value`. A key that `set` answers `false` is unknown.
fn fields(
    table: &Value<'_>,
    mut set: impl FnMut(&str, &Value<'_>) -> Result<bool, Bad>,
) -> Result<(), Bad> {
    for (key, value) in want(table, table.get_ref().as_table(), "not a table")? {
        if !set(key.get_ref(), value)? {
            return Err((key.span().start, "unknown key"));
        }
    }
    Ok(())
}

fn want<T>(value: &Value<'_>, found: Option<T>, check: &'static str) -> Result<T, Bad> {
    found.ok_or((value.span().start, check))
}

fn boolean(value: &Value<'_>) -> Result<bool, Bad> {
    want(value, value.get_ref().as_bool(), "not a boolean")
}

fn string(value: &Value<'_>) -> Result<String, Bad> {
    want(value, value.get_ref().as_str().map(str::to_owned), "not a string")
}

fn absolute(value: &Value<'_>) -> Result<PathBuf, Bad> {
    let path = PathBuf::from(string(value)?);
    want(value, path.is_absolute().then_some(path), "not an absolute path")
}

fn list<T>(value: &Value<'_>, item: fn(&Value<'_>) -> Result<T, Bad>) -> Result<Vec<T>, Bad> {
    want(value, value.get_ref().as_array(), "not a list")?.iter().map(item).collect()
}

#[cfg(test)]
mod tests;
