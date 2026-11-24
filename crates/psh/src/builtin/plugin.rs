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

/// What the shell takes from `plugin.lua`: the name, and the lists by key.
pub(crate) type Manifest = (String, Vec<(&'static str, Vec<String>)>);

pub(super) fn plugin(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let args: Vec<String> = args.iter().map(|arg| lossy(arg)).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let errors = match args.as_slice() {
        ["add", source, tag @ ..] if tag.len() < 2 => {
            add(sh, source, tag.first().copied()).err().into_iter().collect()
        }
        ["list"] => match list(sh) {
            Ok(text) => return write_out(src, offset, "plugin list", text.as_bytes()),
            Err(message) => vec![message],
        },
        ["update", names @ ..] => each(sh, names, update),
        ["remove", names @ ..] if !names.is_empty() => each(sh, names, remove),
        _ => {
            report(src, offset, format_args!("plugin: {USAGE}"));
            return 2;
        }
    };
    for message in &errors {
        report(src, offset, format_args!("plugin {}: {message}", args.first().unwrap_or(&"")));
    }
    u8::from(!errors.is_empty())
}

/// Does `change` for each of `names`, or for all plugins when there is none. Gives the errors.
fn each(
    sh: &mut Shell,
    names: &[&str],
    change: fn(&mut Shell, &str) -> Result<(), String>,
) -> Vec<String> {
    let all: Vec<String> = match lock(sh) {
        Ok(lock) if names.is_empty() => lock.into_keys().collect(),
        Ok(_) => names.iter().map(ToString::to_string).collect(),
        Err(message) => return vec![message],
    };
    all.iter().filter_map(|name| Some(format!("{name}: {}", change(sh, name).err()?))).collect()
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
pub(crate) fn find(sh: &Shell, source: &str, tag: &str) -> Result<(PathBuf, Manifest), String> {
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
            let hint = format!("plugin add {source} {tag}");
            format!("plugin {name} is not installed: {}", hint.trim_end())
        })?
    };
    let manifest = read(&dir).map_err(|message| format!("plugin {source}: {message}"))?;
    Ok((dir, manifest))
}

/// The manifest of the plugin in `dir`.
fn read(dir: &Path) -> Result<Manifest, String> {
    let text = fs::read(dir.join("plugin.lua"));
    manifest(&text.map_err(|err| format!("plugin.lua: {}", sys::error_text(&err)))?)
}

/// Reads the text of a `plugin.lua`, which runs in a Lua state of its own with nothing in it.
fn manifest(text: &[u8]) -> Result<Manifest, String> {
    let run = || -> mlua::Result<_> {
        let lua = Lua::new_with(StdLib::NONE, LuaOptions::default())?;
        lua::watch(&lua, 10_000)?;
        let chunk = lua.load(text).set_name("=plugin.lua").set_mode(ChunkMode::Text);
        let table: Table = chunk.set_environment(lua.create_table()?).eval()?;
        let lazy: Table = table.get::<Option<_>>("lazy")?.map_or_else(|| lua.create_table(), Ok)?;
        let list = |key| {
            let from = if key == "requires" { &table } else { &lazy };
            Ok((key, from.get::<Option<_>>(key)?.unwrap_or_default()))
        };
        let keys = ["requires", "commands", "completions", "events"];
        let lists = keys.into_iter().map(list).collect::<mlua::Result<_>>()?;
        let name: Option<String> = table.get("name")?;
        Ok(((name.unwrap_or_default(), lists), table.get::<Option<String>>("psh")?))
    };
    let (manifest, psh) = run().map_err(|err| match lua::message(&err) {
        message if message.starts_with("plugin.lua:") => message,
        message => format!("plugin.lua: {message}"),
    })?;
    if !is_name(&manifest.0) {
        return Err("plugin.lua: name: a-z, 0-9, _ and - expected".to_owned());
    }
    let parts = |version: &str| version.split('.').map(|n| n.parse().ok()).collect();
    let ours: Option<Vec<u64>> = parts(crate::VERSION);
    // A text that is not a version is newer too.
    match psh {
        Some(psh) if parts(&psh).is_none_or(|needed| Some(needed) > ours) => {
            Err(format!("plugin.lua: {} needs psh {psh}", manifest.0))
        }
        _ => Ok(manifest),
    }
}

/// True for the name of a plugin, which is also the name of its folder.
fn is_name(name: &str) -> bool {
    let valid = |b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-');
    !name.is_empty() && name.bytes().all(valid)
}

/// The folder of `config.lua` and of the lock file.
fn config(sh: &Shell) -> Result<PathBuf, String> {
    Ok(sh.xdg_dir(b"XDG_CONFIG_HOME", ".config").ok_or("HOME is not set")?.join("pumice"))
}

/// The folder of the clones.
fn folder(sh: &Shell) -> Result<PathBuf, String> {
    let data = sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").ok_or("HOME is not set")?;
    Ok(data.join("pumice/plugins"))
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

fn add(sh: &mut Shell, source: &str, tag: Option<&str>) -> Result<(), String> {
    let _valid = lock(sh)?;
    let folder = folder(sh)?;
    fs::create_dir_all(&folder).map_err(|err| at(&folder, &err))?;
    let new = folder.join(format!(".new-{}", sys::pid()));
    let result = install(sh, &new, source, tag);
    if result.is_err() {
        // It is not there when the clone itself failed.
        drop(fs::remove_dir_all(&new));
    }
    result
}

/// Clones `source` to `new`, and then gives the folder its name.
fn install(sh: &mut Shell, new: &Path, source: &str, tag: Option<&str>) -> Result<(), String> {
    let path = new.to_str().ok_or("a path is not valid UTF-8")?;
    drop(git(sh, None, &["clone", "-o", "origin", "--", &url(source), path])?);
    if let Some(tag) = tag {
        let tag = format!("refs/tags/{tag}");
        drop(git(sh, Some(new), &["checkout", "-q", "--detach", &tag])?);
    }
    let name = read(new)?.0;
    let dir = new.with_file_name(&name);
    if dir.symlink_metadata().is_ok() {
        return Err(format!("{name}: already installed"));
    }
    let commit = git(sh, Some(new), &["rev-parse", "HEAD"])?;
    // git makes the path of a local repository absolute.
    let url = git(sh, Some(new), &["config", "remote.origin.url"])?;
    fs::rename(new, &dir).map_err(|err| at(&dir, &err))?;
    // With no lock entry the clone does not stay; the message is the one of the lock file.
    change_lock(sh, |lock| drop(lock.insert(name, (url, commit))))
        .inspect_err(|_| drop(fs::remove_dir_all(&dir)))
}

/// Moves the clone to the tag of `psh.plugin`, or else to the default branch of the remote.
fn update(sh: &mut Shell, name: &str) -> Result<(), String> {
    let (url_locked, _) = lock(sh)?.remove(name).ok_or("not installed")?;
    let dir = folder(sh)?.join(name);
    let declared = lua::plugins(sh).into_iter().find(|row| url(&row.0) == url_locked);
    let tag = declared.and_then(|row| row.1);
    let target = tag.map_or_else(|| "HEAD".to_owned(), |tag| format!("refs/tags/{tag}"));
    drop(git(sh, Some(&dir), &["fetch", "-q", "origin", &target])?);
    // The manifest comes first, so that a version that psh can not load is not taken.
    let text = git(sh, Some(&dir), &["cat-file", "blob", "FETCH_HEAD:plugin.lua"])?;
    let new = manifest(text.as_bytes())?.0;
    if new != name {
        return Err(format!("the name is now {new}"));
    }
    drop(git(sh, Some(&dir), &["checkout", "-q", "--detach", "FETCH_HEAD"])?);
    let commit = git(sh, Some(&dir), &["rev-parse", "HEAD"])?;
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
    let local = lua::plugins(sh).into_iter().filter(|row| is_folder(&row.0));
    lines.extend(local.filter_map(|row| Some(format!("{} local {}\n", row.2?, row.0))));
    Ok(lines.concat())
}
