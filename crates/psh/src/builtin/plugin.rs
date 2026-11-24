//! `plugin add|update|remove|list`: the plugins of the user as git clones, and their lock file (0015,
//! 0033). The clones are read with git only: no hook and no other file of a clone runs here.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use mlua::chunk::ChunkMode;
use mlua::{Lua, LuaOptions, StdLib, Table};
use serde_json::{Value, json};

use super::vars::quote;
use super::write_out;
use crate::lua;
use crate::shell::{Shell, report};
use crate::{subst, sys};

const USAGE: &str = "usage: plugin add source [tag] | update [name...] | remove name... | list";

/// `git` with no question on the terminal, no hooks and no submodules. The variables that give it
/// another repository than the clone are not for it.
const GIT: &[u8] = b"\\unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY \
GIT_NAMESPACE; GIT_TERMINAL_PROMPT=0 \\exec git -c core.hooksPath=/dev/null -c submodule.recurse=false";

/// The plugins of the lock file by name: the URL and the commit.
type Lock = BTreeMap<String, (String, String)>;

/// What the shell takes from `plugin.lua`.
#[derive(Debug)]
pub(crate) struct Manifest {
    pub(crate) name: String,
    pub(crate) requires: Vec<String>,

    /// The triggers of `lazy`, by kind.
    pub(crate) lazy: [(&'static str, Vec<String>); 3],
}

pub(super) fn plugin(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let (command, operands) = args.split_first().map_or((&b""[..], args), |(c, rest)| (c, rest));
    let fail = |message: &str| {
        report(src, offset, format_args!("plugin{message}"));
        1
    };
    let operands: Vec<_> = operands.iter().map(|arg| String::from_utf8_lossy(arg)).collect();
    let result = match (command, operands.as_slice()) {
        (b"add", [source]) => add(sh, source, None),
        (b"add", [source, tag]) => add(sh, source, Some(tag)),
        (b"list", []) => match list(sh) {
            Ok(text) => return write_out(src, offset, "plugin list", text.as_bytes()),
            Err(message) => Err(message),
        },
        (b"update" | b"remove", names) if command == b"update" || !names.is_empty() => {
            let all = match lock(sh) {
                Ok(lock) if names.is_empty() => lock.into_keys().collect(),
                Ok(_) => names.iter().map(ToString::to_string).collect::<Vec<_>>(),
                Err(message) => return fail(&format!(" {}: {message}", lossy(command))),
            };
            // A plugin that fails does not stop the ones after it.
            let change = if command == b"update" { update } else { remove };
            return all.iter().fold(0, |status, name| match change(sh, name) {
                Ok(()) => status,
                Err(message) => fail(&format!(" {}: {name}: {message}", lossy(command))),
            });
        }
        _ => {
            fail(&format!(": {USAGE}"));
            return 2;
        }
    };
    result.map_or_else(|message| fail(&format!(" {}: {message}", lossy(command))), |()| 0)
}

fn lossy(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}

/// The URL that git gets for `source`.
pub(crate) fn url(source: &str) -> String {
    let scheme = if source.starts_with("github.com/") { "https://" } else { "" };
    format!("{scheme}{source}")
}

/// True for the source of `psh.plugin` that is a folder.
pub(crate) fn is_folder(source: &str) -> bool {
    ["/", "~/", "./"].iter().any(|start| source.starts_with(start))
}

/// The folder and the manifest of a source of `psh.plugin`.
pub(crate) fn find(
    sh: &Shell,
    source: &str,
    tag: Option<&str>,
) -> Result<(PathBuf, Manifest), String> {
    let dir = if let Some(path) = source.strip_prefix("~/") {
        let home = sh.var(b"HOME").filter(|home| !home.is_empty()).ok_or("HOME is not set")?;
        Path::new(OsStr::from_bytes(home)).join(path)
    } else if let Some(path) = source.strip_prefix("./") {
        // The current folder can belong to another user, and it changes.
        config(sh)?.join(path)
    } else if is_folder(source) {
        PathBuf::from(source)
    } else {
        let url = url(source);
        let folder = folder(sh)?;
        let entry = lock(sh)?.into_iter().find(|(_, entry)| entry.0 == url);
        entry.map(|(name, _)| folder.join(name)).filter(|dir| dir.is_dir()).ok_or_else(|| {
            let last = source.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or(source);
            let name = last.trim_end_matches(".git");
            let tag = tag.map_or_default(|tag| format!(" {tag}"));
            format!("plugin {name} is not installed: plugin add {source}{tag}")
        })?
    };
    let file = dir.join("plugin.lua");
    let failed = |message: String| format!("plugin {source}: {}: {message}", file.display());
    let text = fs::read(&file).map_err(|err| failed(sys::error_text(&err)))?;
    let manifest = manifest(&text)
        .map_err(|message| failed(message.trim_start_matches("plugin.lua: ").to_owned()))?;
    Ok((dir, manifest))
}

/// Reads the text of a `plugin.lua`, which runs in a Lua state of its own with nothing in it.
fn manifest(text: &[u8]) -> Result<Manifest, String> {
    let read = || -> mlua::Result<_> {
        let lua = Lua::new_with(StdLib::NONE, LuaOptions::default())?;
        lua::watch(&lua, 10_000)?;
        let chunk = lua.load(text).set_name("=plugin.lua").set_mode(ChunkMode::Text);
        let table: Table = chunk.set_environment(lua.create_table()?).eval()?;
        let names = |from: &Table, key| from.get::<Option<Vec<String>>>(key);
        let triggers = table.get::<Option<Table>>("lazy")?;
        let mut lazy =
            [("commands", Vec::new()), ("completions", Vec::new()), ("events", Vec::new())];
        for (kind, list) in &mut lazy {
            let given = triggers.as_ref().map(|triggers| names(triggers, *kind)).transpose()?;
            *list = given.flatten().unwrap_or_default();
        }
        let name: Option<String> = table.get("name")?;
        let requires = names(&table, "requires")?.unwrap_or_default();
        let psh: Option<String> = table.get("psh")?;
        Ok((Manifest { name: name.unwrap_or_default(), requires, lazy }, psh))
    };
    let (manifest, psh) = read().map_err(|err| match lua::message(&err) {
        message if message.starts_with("plugin.lua:") => message,
        message => format!("plugin.lua: {message}"),
    })?;
    if !is_name(&manifest.name) {
        return Err("plugin.lua: name: a-z, 0-9, _ and - expected".to_owned());
    }
    let name = &manifest.name;
    if let Some(psh) = psh {
        let parts = |version: &str| {
            version.split('.').map(|n| n.parse().ok()).collect::<Option<Vec<u64>>>()
        };
        let needed =
            parts(&psh).ok_or_else(|| format!("plugin.lua: {name}: psh: not a version"))?;
        if Some(needed) > parts(crate::VERSION) {
            return Err(format!("plugin.lua: {name} needs psh {psh}"));
        }
    }
    Ok(manifest)
}

/// True for the name of a plugin, which is also the name of its folder.
fn is_name(name: &str) -> bool {
    let valid = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-';
    !name.is_empty() && name.bytes().all(valid)
}

/// The folder of `config.lua` and of the lock file.
fn config(sh: &Shell) -> Result<PathBuf, String> {
    let dir = sh.xdg_dir(b"XDG_CONFIG_HOME", ".config").ok_or("HOME is not set")?;
    Ok(dir.join("pumice"))
}

/// The folder of the clones.
fn folder(sh: &Shell) -> Result<PathBuf, String> {
    let dir = sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").ok_or("HOME is not set")?;
    Ok(dir.join("pumice/plugins"))
}

fn lock(sh: &Shell) -> Result<Lock, String> {
    let path = config(sh)?.join("plugins.lock");
    let text = match fs::read(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Lock::new()),
        Err(err) => return Err(at(&path, &err)),
    };
    let parse = || -> Option<Lock> {
        let value: Value = serde_json::from_slice(&text).ok()?;
        value.get("version").filter(|version| **version == json!(1))?;
        let entry = |(name, entry): (&String, &Value)| {
            let field = |key| entry.get(key)?.as_str().map(str::to_owned);
            is_name(name).then_some((name.clone(), (field("url")?, field("commit")?)))
        };
        value.get("plugins")?.as_object()?.iter().map(entry).collect()
    };
    parse().ok_or_else(|| format!("{}: not a lock file of version 1", path.display()))
}

/// Writes the lock file after `change`.
/// shortcut: two `plugin` commands at the same moment can lose a change; lock the file when that occurs.
fn change_lock(sh: &Shell, change: impl FnOnce(&mut Lock)) -> Result<(), String> {
    let mut lock = lock(sh)?;
    change(&mut lock);
    let entry = |(name, (url, commit))| (name, json!({ "url": url, "commit": commit }));
    let plugins: serde_json::Map<_, _> = lock.into_iter().map(entry).collect();
    let text = format!("{:#}\n", json!({ "version": 1, "plugins": plugins }));
    let dir = config(sh)?;
    fs::create_dir_all(&dir).map_err(|err| at(&dir, &err))?;
    // A lock file that is a link into another folder stays one.
    let path = dir.join("plugins.lock");
    let path = fs::canonicalize(&path).unwrap_or(path);
    let tmp = path.with_extension("lock.tmp");
    fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, &path)).map_err(|err| at(&path, &err))
}

fn at(path: &Path, err: &std::io::Error) -> String {
    format!("{}: {}", path.display(), sys::error_text(err))
}

/// Runs git with `args`, in the clone `dir` when there is one. Gives its output.
fn git(sh: &mut Shell, dir: Option<&Path>, args: &[&str]) -> Result<String, String> {
    let mut text = GIT.to_vec();
    let mut add = |arg: &[u8]| {
        text.push(b' ');
        quote(arg, &mut text);
    };
    if let Some(dir) = dir {
        // With no `--git-dir`, git takes the repository of a folder above a clone that has none.
        add(b"-C");
        add(dir.as_os_str().as_bytes());
        add(b"--git-dir=.git");
    }
    for arg in args {
        add(arg.as_bytes());
    }
    let text = String::from_utf8(text).map_err(|_| "a path is not valid UTF-8")?;
    let program = psh_syntax::parse("").program;
    match subst::output(sh, "", 0, (&program, Some(&text))) {
        Ok(out) if sh.subst_status == 0 => Ok(lossy(&out)),
        _ => Err(format!("git {} failed", args.first().copied().unwrap_or_default())),
    }
}

fn head(sh: &mut Shell, dir: &Path) -> Result<String, String> {
    git(sh, Some(dir), &["rev-parse", "HEAD"])
}

fn add(sh: &mut Shell, source: &str, tag: Option<&str>) -> Result<(), String> {
    let _valid = lock(sh)?;
    let folder = folder(sh)?;
    fs::create_dir_all(&folder).map_err(|err| at(&folder, &err))?;
    let new = folder.join(format!(".new-{}", sys::pid()));
    let result = install(sh, &folder, &new, source, tag);
    if result.is_err() {
        // It is not there when the clone itself failed.
        drop(fs::remove_dir_all(&new));
    }
    result
}

/// Clones `source` to `new`, and moves it to its name in `folder`.
fn install(
    sh: &mut Shell,
    folder: &Path,
    new: &Path,
    source: &str,
    tag: Option<&str>,
) -> Result<(), String> {
    let path = new.to_str().ok_or("a path is not valid UTF-8")?;
    drop(git(sh, None, &["clone", "-o", "origin", "--", &url(source), path])?);
    if let Some(tag) = tag {
        let tag = format!("refs/tags/{tag}");
        drop(git(sh, Some(new), &["checkout", "-q", "--detach", &tag])?);
    }
    let file = new.join("plugin.lua");
    let text = fs::read(&file).map_err(|err| format!("plugin.lua: {}", sys::error_text(&err)))?;
    let name = manifest(&text)?.name;
    let dir = folder.join(&name);
    if dir.symlink_metadata().is_ok() {
        return Err(format!("{name}: already installed"));
    }
    let commit = head(sh, new)?;
    // git makes the path of a local repository absolute.
    let url = git(sh, Some(new), &["config", "remote.origin.url"])?;
    fs::rename(new, &dir).map_err(|err| at(&dir, &err))?;
    change_lock(sh, |lock| drop(lock.insert(name, (url, commit)))).inspect_err(|_| {
        // The message is the one of the lock file.
        drop(fs::remove_dir_all(&dir));
    })
}

/// Moves the clone to the tag of `psh.plugin`, or else to the default branch of the remote.
fn update(sh: &mut Shell, name: &str) -> Result<(), String> {
    let (url_locked, _) = lock(sh)?.remove(name).ok_or("not installed")?;
    let dir = folder(sh)?.join(name);
    let declared = lua::plugins(sh).into_iter().find(|plugin| url(&plugin.source) == url_locked);
    let tag = declared.and_then(|plugin| plugin.tag);
    let target = tag.map_or_else(|| "HEAD".to_owned(), |tag| format!("refs/tags/{tag}"));
    drop(git(sh, Some(&dir), &["fetch", "-q", "origin", &target])?);
    // The manifest comes first, so that a version that psh can not load is not taken.
    let text = git(sh, Some(&dir), &["cat-file", "blob", "FETCH_HEAD:plugin.lua"])?;
    let new = manifest(text.as_bytes())?.name;
    if new != name {
        return Err(format!("the name is now {new}"));
    }
    drop(git(sh, Some(&dir), &["checkout", "-q", "--detach", "FETCH_HEAD"])?);
    let commit = head(sh, &dir)?;
    change_lock(sh, |lock| drop(lock.insert(new, (url_locked, commit))))
}

fn remove(sh: &mut Shell, name: &str) -> Result<(), String> {
    let dir = folder(sh)?.join(name);
    let there = is_name(name) && dir.symlink_metadata().is_ok();
    if !there && !lock(sh)?.contains_key(name) {
        return Err("not installed".to_owned());
    }
    if there {
        fs::remove_dir_all(&dir).map_err(|err| at(&dir, &err))?;
    }
    change_lock(sh, |lock| drop(lock.remove(name)))
}

fn list(sh: &Shell) -> Result<String, String> {
    let mut lines: Vec<_> = lock(sh)?
        .into_iter()
        .map(|(name, (url, commit))| {
            format!("{name} {} {url}\n", commit.get(..7).unwrap_or(&commit))
        })
        .collect();
    let local = lua::plugins(sh).into_iter().filter(|plugin| is_folder(&plugin.source));
    lines.extend(local.filter_map(|p| Some(format!("{} local {}\n", p.name?, p.source))));
    Ok(lines.concat())
}
