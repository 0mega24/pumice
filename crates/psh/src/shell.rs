//! Shell state, control flow and diagnostics.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{CString, OsStr};
use std::fmt::{self, Display, Formatter};
use std::io::{self, Write};
use std::os::fd::{OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use psh_editor::Theme;
use psh_syntax::{CompoundCommand, STACK_RAN_OUT, is_name_char, is_name_start};
use serde_json::json;

use crate::arith;
use crate::builtin::compgen::Completions;
use crate::builtin::timings::Timings;
use crate::bytes::lines_for;
#[cfg(feature = "data")]
use crate::data;
use crate::helper::Live;
use crate::history::History;
use crate::ipc::Ipc;
use crate::prompt::Commands;
use crate::{policy, sys};

/// The state of one shell execution environment (XCU 2.12). A subshell gets a copy.
#[derive(Debug, Default)]
#[expect(clippy::struct_excessive_bools, reason = "each is a state of its own")]
pub(crate) struct Shell {
    /// The exit status of the last pipeline (`$?`).
    pub(crate) status: u8,

    /// The exit status of the last command substitution of the current command (XCU 2.9.1.1).
    pub(crate) subst_status: u8,

    /// The options from the command line.
    pub(crate) options: Options,

    /// `FUNCNEST`: the most function calls that can be open; 0 is no limit.
    pub(crate) funcnest: usize,

    /// True while a command of `unguarded` runs: the guard checks nothing.
    pub(crate) unguarded: bool,

    /// Paths found by the command search, by command name (XCU 2.9.1.4).
    pub(crate) hash: HashMap<Vec<u8>, PathBuf>,

    /// The folder that startup or the last `cd` set. The prompt escapes read it: as in zsh, an
    /// assignment to `PWD` does not change it.
    pub(crate) cwd: Vec<u8>,

    /// The folders under the stack: entry 1 is the last. The current folder is not in it.
    pub(crate) dirstack: Vec<Vec<u8>>,

    /// The named directories of `hash -d`, by name: `~name` is the folder.
    pub(crate) named_dirs: BTreeMap<Vec<u8>, Vec<u8>>,

    /// The descriptors that hold saved copies while a command with redirections runs.
    pub(crate) saved_fds: Vec<RawFd>,

    /// The pipe ends of the process substitutions of the commands that run.
    pub(crate) process_fds: Vec<RawFd>,

    /// The numbers that the redirections of the command that expands now change.
    pub(crate) redirect_fds: Vec<RawFd>,

    /// A command that runs now redirects its descriptor 1: its programs are not capped.
    pub(crate) stdout_moved: bool,

    /// The data command that runs now.
    #[cfg(feature = "data")]
    pub(crate) stage: Option<data::Stage>,

    /// The processes of process substitutions that are not reaped.
    pub(crate) process_pids: Vec<i32>,

    /// The variables by name (XCU 2.5.3).
    pub(crate) vars: HashMap<Vec<u8>, Var>,

    /// The positional parameters, `$1` first (XCU 2.5.1).
    pub(crate) positional: Vec<Vec<u8>>,

    /// The function calls that run.
    pub(crate) frames: Vec<Frame>,

    /// The name and the file of the script, and of each function call and sourced file that runs.
    /// It is not [`Self::frames`]: a sourced file is no scope of `local`.
    pub(crate) calls: Vec<Call>,

    /// `unset FUNCNAME` ran: it is then a variable like each other one, as in bash.
    pub(crate) plain_funcname: bool,

    /// The depths in `calls` that `FUNCNAME` skips, and whether the call of the caller hid it when
    /// a function that ran `unset 'FUNCNAME[i]'` returned (bash does so).
    pub(crate) funcname_holes: Vec<(usize, bool)>,

    /// The name of the shell or of the script (`$0`).
    pub(crate) name: Vec<u8>,

    /// The process ID of the shell (`$$`). A subshell keeps the value of its parent.
    pub(crate) pid: i32,

    /// The process ID of the last asynchronous list or process substitution (`$!`).
    pub(crate) last_bg: Option<i32>,

    /// The number of loops that run the current command, for `break` and `continue`. A function
    /// call starts again at 0, as in dash.
    pub(crate) loop_depth: u32,

    /// The place of the next `getopts` call: the word (1 for the first) and the byte in it, 0 at
    /// the start of the word. Assigning `OPTIND` sets it to that word, as dash does. dash keeps
    /// the byte for options that are grouped in one word (`-ab`) and `OPTIND` can not show it.
    pub(crate) getopts: (usize, usize),

    /// The functions by name (XCU 2.9.5).
    pub(crate) functions: HashMap<Vec<u8>, Rc<Function>>,

    /// The jobs, in start order. Without job control a finished one keeps its status, so `wait` can
    /// give it more than once, as dash does.
    pub(crate) jobs: Vec<Job>,

    /// The processes of the jobs that a prompt reported as ended, for `wait` (XCU 2.11).
    pub(crate) reported: HashMap<i32, sys::Change>,

    /// The job number of `%+` (XCU `jobs`).
    pub(crate) current: Option<usize>,

    /// The job number of `%-`.
    pub(crate) previous: Option<usize>,

    /// True while `-m` is on in this shell: each job runs in its own process group (XCU 2.11).
    pub(crate) job_control: bool,

    /// Set when job control has a terminal.
    pub(crate) terminal: Option<Terminal>,

    /// The text of the pipeline that runs, for the job that it starts.
    pub(crate) job_text: String,

    /// Where the simple command that runs ends in its source text.
    pub(crate) command_end: usize,

    /// 2 after `exit` warned of stopped jobs; less at each prompt. A second `exit` at once exits.
    pub(crate) exit_warning: u8,

    /// Set for the next simple command only: it is the last thing a child shell does, so it
    /// replaces the child with its program and does not fork again (`$!` is then the program).
    pub(crate) exec_last: bool,

    /// The process ID of the child that runs an asynchronous list: it is `$!` of its parent.
    pub(crate) async_pid: i32,

    /// The trap actions by signal number; 0 is `EXIT`. An empty action ignores the signal.
    pub(crate) traps: HashMap<i32, Vec<u8>>,

    /// The `$?` from before the running trap action: the default status of `exit` and `return`
    /// there (XCU `exit`, `return`); a function called there does not see it.
    pub(crate) trap_status: Option<u8>,

    /// The traps of the shell that started a command substitution, which `trap` there still lists.
    pub(crate) parent_traps: HashMap<i32, Vec<u8>>,

    /// The alias values by name (XCU 2.3.1).
    pub(crate) aliases: HashMap<Vec<u8>, Vec<u8>>,

    /// True while a command runs where its status is tested (`if`, `&&`, `!`, ...): `set -e` does
    /// not exit there (XCU 2.8.1). A subshell and a function call keep it.
    pub(crate) errexit_ignored: bool,

    /// `--repl`: the last `Flow::Exit` came from errexit, which ends one input, not the session.
    pub(crate) errexited: std::cell::Cell<bool>,

    /// The commands of an interactive shell, and the file that holds them.
    pub(crate) history: History,

    /// The Lua state, made when `config.lua` or `lua` first needs it. Only an interactive shell and
    /// its subshells have one.
    pub(crate) lua: Option<mlua::Lua>,

    /// The names of the commands that `psh.command` made. The functions stay in the Lua state.
    pub(crate) commands: HashSet<Vec<u8>>,

    /// The names of the data commands that `psh.data.command` made.
    #[cfg(feature = "data")]
    pub(crate) data_commands: HashSet<Vec<u8>>,

    /// The abbreviations of `psh.abbr` by word: the text, and whether it also works after the
    /// command name.
    pub(crate) abbrs: HashMap<Vec<u8>, (Vec<u8>, bool)>,

    /// The file that `.` is reading, for the messages of its syntax errors.
    pub(crate) file: Option<String>,

    /// The text of `## name: text` lines of the files that were read, and the `desc` of the commands.
    pub(crate) docs: BTreeMap<Vec<u8>, Vec<u8>>,

    /// The colors of `psh.theme`.
    pub(crate) theme: Theme,

    /// The options of `psh.table`.
    #[cfg(feature = "data")]
    pub(crate) table: data::TableOptions,

    /// The names of the themes that `psh.table.theme` defined (their specs stay in Lua).
    #[cfg(feature = "data")]
    pub(crate) table_themes: std::collections::BTreeSet<String>,

    /// The commands of the async segments of `psh.prompt`.
    pub(crate) prompt: Commands,

    /// The specs of `complete`.
    pub(crate) completions: Completions,

    /// The helpers of `psh.spawn` that are open.
    pub(crate) helpers: Live,

    /// The control socket of an interactive shell.
    pub(crate) ipc: Ipc,

    /// What `timings` prints. The Lua state records into it too.
    pub(crate) timings: Rc<RefCell<Timings>>,

    /// A hook of `chpwd` or a `cd -q` runs: a change of the folder runs no hook of `chpwd`.
    pub(crate) no_chpwd: bool,

    /// `psh.opt.timings_warn` is off.
    pub(crate) timings_quiet: bool,
}

/// The name and the file of an entry of [`Shell::calls`].
pub(crate) type Call = (Rc<[u8]>, Rc<[u8]>);

/// A job: the processes of one pipeline or asynchronous list (XBD 3.204).
#[derive(Debug)]
pub(crate) struct Job {
    /// The number of `%n`: the lowest one that was free when the job started, as in dash.
    pub(crate) number: usize,

    /// The process group with job control, else the first process.
    pub(crate) pgid: i32,

    /// Each process with its last change of state; `None` while it runs.
    pub(crate) procs: Vec<(i32, Option<sys::Change>)>,

    /// The state changed, and the shell has not reported it yet.
    pub(crate) changed: bool,

    /// `wait` gave the status: the report then forgets the processes (XCU `wait`).
    pub(crate) waited: bool,

    /// The command text, as `jobs` shows it.
    pub(crate) text: String,
}

/// The terminal of a shell with job control.
#[derive(Debug)]
pub(crate) struct Terminal {
    /// A copy of the descriptor, close-on-exec.
    pub(crate) fd: OwnedFd,

    /// The process group that had the terminal before; it gets it back when the shell ends.
    pub(crate) group: i32,

    /// The mode of the shell, set again when a job stops or a signal ends it.
    pub(crate) mode: Option<sys::Termios>,
}

/// A function definition. A call clones the `Rc`, so that the function can redefine or unset
/// itself while it runs.
#[derive(Debug)]
pub(crate) struct Function {
    pub(crate) body: Rc<CompoundCommand>,

    /// The text that the spans of `body` point into: one copy for each source text.
    pub(crate) src: Rc<str>,

    /// The name, for `FUNCNAME`.
    pub(crate) name: Rc<[u8]>,

    /// The file that defined it, for `BASH_SOURCE`.
    pub(crate) file: Rc<[u8]>,
}

/// A variable; `value` is `None` when exported or read-only but not set. `integer` is `declare -i`:
/// an assignment evaluates the value. `lua` (`PS1` only): `psh.prompt` ran after it was set.
#[derive(Debug, Clone, Default)]
#[expect(clippy::struct_excessive_bools, reason = "one flag per attribute of `declare`")]
pub(crate) struct Var {
    pub(crate) value: Option<Value>,
    pub(crate) exported: bool,
    pub(crate) readonly: bool,
    pub(crate) integer: bool,
    pub(crate) lua: bool,
}

/// Variables by name, as they were before a change that ends.
pub(crate) type Saved = Vec<(Vec<u8>, Option<Var>)>;

/// What `local` hides in a function call, or the assignments before a command hide while it runs.
#[derive(Debug, Default)]
pub(crate) struct Frame {
    pub(crate) vars: Saved,

    /// `Shell::getopts` as it was before `OPTIND` became local, or before the assignments.
    pub(crate) getopts: Option<(usize, usize)>,

    /// Of the assignments before a command: no function, so `local` does not see it.
    pub(crate) temporary: bool,

    /// The options at the start of the function, and whether `setopt localoptions` puts them back.
    pub(crate) options: (Options, bool),

    /// The traps that `setopt localtraps` puts back.
    pub(crate) traps: Option<HashMap<i32, Vec<u8>>>,
}

/// The value of a variable.
#[derive(Debug, Clone)]
pub(crate) enum Value {
    Scalar(Vec<u8>),
    Indexed(BTreeMap<usize, Vec<u8>>),
    Assoc(BTreeMap<Vec<u8>, Vec<u8>>),
}

impl Value {
    /// The items of an indexed array; a scalar becomes the element 0.
    pub(crate) fn into_indexed(self) -> BTreeMap<usize, Vec<u8>> {
        match self {
            Self::Scalar(value) => BTreeMap::from([(0, value)]),
            Self::Indexed(items) => items,
            Self::Assoc(_) => BTreeMap::new(),
        }
    }

    pub(crate) fn get(&self, key: &Key) -> Option<&[u8]> {
        match (self, key) {
            (Self::Indexed(items), Key::Index(index)) => items.get(index).map(Vec::as_slice),
            (Self::Assoc(items), Key::Name(name)) => items.get(name).map(Vec::as_slice),
            (Self::Assoc(items), Key::Index(0)) => items.get(&b"0"[..]).map(Vec::as_slice),
            (Self::Scalar(value), Key::Index(0)) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn values(&self) -> Vec<&[u8]> {
        match self {
            Self::Scalar(value) => vec![value],
            Self::Indexed(items) => items.values().map(Vec::as_slice).collect(),
            Self::Assoc(items) => items.values().map(Vec::as_slice).collect(),
        }
    }

    pub(crate) fn keys(&self) -> Vec<Vec<u8>> {
        match self {
            Self::Scalar(_) => vec![b"0".to_vec()],
            Self::Indexed(items) => items.keys().map(|i| i.to_string().into_bytes()).collect(),
            Self::Assoc(items) => items.keys().cloned().collect(),
        }
    }
}

/// The place of an element: the kind of the array gives the variant.
#[derive(Debug, Clone)]
pub(crate) enum Key {
    Index(usize),
    Name(Vec<u8>),

    /// No element: the number that `(I)` found is the value.
    Found(usize),
}

impl Var {
    /// Sets the element `key`, which makes a scalar the element 0 of an array. With no key, sets
    /// the scalar or the element 0.
    fn set(&mut self, key: Option<Key>, value: Vec<u8>) {
        match (&mut self.value, key) {
            (Some(Value::Assoc(items)), Some(Key::Name(name))) => drop(items.insert(name, value)),
            (Some(Value::Assoc(items)), _) => drop(items.insert(b"0".to_vec(), value)),
            (Some(Value::Indexed(items)), None) => drop(items.insert(0, value)),
            (old, Some(Key::Index(index))) => {
                let mut items = old.take().map_or_else(BTreeMap::new, Value::into_indexed);
                drop(items.insert(index, value));
                *old = Some(Value::Indexed(items));
            }
            (old, _) => *old = Some(Value::Scalar(value)),
        }
    }
}

/// The value of `IFS` at startup, and its effect when it is not set (XCU 2.5.3).
pub(crate) const DEFAULT_IFS: &[u8] = b" \t\n";

/// True when `name` is a valid variable name (XCU 3.235).
pub(crate) fn is_name(name: &[u8]) -> bool {
    name.first().is_some_and(|b| is_name_start(*b)) && name.iter().all(|b| is_name_char(*b))
}

/// Why a variable keeps its value: it is read-only, or an integer and the expression is bad.
#[derive(Debug)]
pub(crate) struct Refused(String);

impl Refused {
    fn read_only() -> Self {
        Self("is read only".to_owned())
    }

    fn protected() -> Self {
        Self("is protected".to_owned())
    }
}

impl Display for Refused {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Shell {
    /// The value of the variable `name` (the element 0 of an array), or `None` when it is not set.
    pub(crate) fn var(&self, name: &[u8]) -> Option<&[u8]> {
        self.element(name, &Key::Index(0))
    }

    /// The folder that the variable `name` gives (`XDG_...`), or else `default` in `HOME`.
    pub(crate) fn xdg_dir(&self, name: &[u8], default: &str) -> Option<PathBuf> {
        let dir = |var| self.var(var).filter(|dir| !dir.is_empty()).map(OsStr::from_bytes);
        dir(name).map(PathBuf::from).or_else(|| Some(Path::new(dir(b"HOME")?).join(default)))
    }

    /// Sets the variable `name` to `value`. With `set -a` the variable is exported.
    pub(crate) fn set_var(&mut self, name: &[u8], value: Vec<u8>) -> Result<(), Refused> {
        self.set_element(name, None, false, value)
    }

    /// A change from outside the script (`psh.var`, `psh.env`, the IPC socket): sets the variable
    /// `name`, or with no value removes it. With `export` it is exported, and no value leaves a
    /// variable that is not. Gives the message of a refusal.
    pub(crate) fn assign(
        &mut self,
        name: &[u8],
        value: Option<Vec<u8>>,
        export: bool,
    ) -> Result<(), String> {
        let shown = String::from_utf8_lossy(name);
        if !is_name(name) {
            return Err(format!("{shown}: not a valid name"));
        }
        let exported = self.vars.get(name).is_some_and(|var| var.exported);
        let done = match value {
            Some(value) => self.set_var(name, value),
            None if export && !exported => Ok(()),
            None => self.unset_var(name),
        };
        done.map_err(|err| format!("{shown}: {err}"))?;
        if let Some(var) = self.vars.get_mut(name) {
            var.exported |= export;
        }
        Ok(())
    }

    /// Sets the element `key` of the variable `name`; with no key, as [`Self::set_var`]. Each value
    /// that the attributes apply to comes through here: an integer variable gets the result of the
    /// expression, and `append` adds to the old value.
    pub(crate) fn set_element(
        &mut self,
        name: &[u8],
        key: Option<Key>,
        append: bool,
        mut value: Vec<u8>,
    ) -> Result<(), Refused> {
        // A value that is computed when read takes no assignment.
        if self.call_items(name).is_some() || self.clock(name).is_some() {
            return Ok(());
        }
        if let Some(var) = self.vars.get(name)
            && !var.readonly
            && (append || var.integer)
        {
            let place = key.as_ref().unwrap_or(&Key::Index(0));
            let old = var.value.as_ref().filter(|_| append).and_then(|old| old.get(place));
            let old = old.unwrap_or_default().to_vec();
            value = if var.integer {
                let old = arith::integer(self, &old, true).map_err(Refused)?;
                let new = arith::integer(self, &value, true).map_err(Refused)?;
                old.wrapping_add(new).to_string().into_bytes()
            } else {
                [old, value].concat()
            };
        }
        if name == b"OPTIND" {
            let word = std::str::from_utf8(&value).ok().and_then(|text| text.parse().ok());
            self.getopts = (word.unwrap_or(1), 0);
        }
        self.change(name, |var| var.set(key, value))
    }

    /// Makes the variable `name` an array: an associative one stays one. It keeps its items only
    /// with `keep`.
    pub(crate) fn make_array(&mut self, name: &[u8], keep: bool) -> Result<(), Refused> {
        self.change(name, |var| {
            let assoc = matches!(var.value, Some(Value::Assoc(_)));
            var.value = Some(match var.value.take().filter(|_| keep) {
                Some(Value::Assoc(items)) => Value::Assoc(items),
                None if assoc => Value::Assoc(BTreeMap::new()),
                old => Value::Indexed(old.map_or_else(BTreeMap::new, Value::into_indexed)),
            });
        })
    }

    /// With `on` (`-g`), exchanges the variable `name` with the global one that a local hides.
    pub(crate) fn swap_global(&mut self, name: &[u8], on: bool) {
        let mut hidden = self.frames.iter_mut().take_while(|_| on).flat_map(|f| &mut f.vars);
        if let Some((_, global)) = hidden.find(|(local, _)| local == name) {
            let current = self.vars.remove(name);
            if let Some(var) = std::mem::replace(global, current) {
                drop(self.vars.insert(name.to_vec(), var));
            }
            self.var_changed(name);
        }
    }

    /// Removes the element `key` of the variable `name`.
    pub(crate) fn unset_element(&mut self, name: &[u8], key: &Key) -> Result<(), Refused> {
        if !self.vars.contains_key(name) {
            return Ok(());
        }
        self.change(name, |var| match (&mut var.value, key) {
            (Some(Value::Indexed(items)), Key::Index(index)) => drop(items.remove(index)),
            (Some(Value::Assoc(items)), Key::Name(text)) => drop(items.remove(text)),
            (Some(Value::Scalar(_)), Key::Index(0)) => var.value = None,
            _ => {}
        })
    }

    pub(crate) fn change(
        &mut self,
        name: &[u8],
        set: impl FnOnce(&mut Var),
    ) -> Result<(), Refused> {
        if policy::variable(self, name) {
            return Err(Refused::protected());
        }
        let exported = self.options.allexport;
        if let Some(var) = self.vars.get_mut(name) {
            if var.readonly {
                return Err(Refused::read_only());
            }
            set(var);
            var.lua = false;
            var.exported |= exported;
        } else {
            let mut var = Var { exported, ..Var::default() };
            set(&mut var);
            drop(self.vars.insert(name.to_vec(), var));
        }
        self.var_changed(name);
        Ok(())
    }

    /// The element `key` of the variable `name`.
    pub(crate) fn element(&self, name: &[u8], key: &Key) -> Option<&[u8]> {
        if let Some(mut items) = self.call_items(name) {
            let Key::Index(index) = key else { return None };
            // The indexes of `FUNCNAME` stay where they are around a hole.
            let top = self.calls.len().checked_sub(1 + index)?;
            if name != b"FUNCNAME" {
                return items.nth(*index);
            }
            let hole = self.funcname_holes.iter().any(|&(depth, _)| depth == top);
            return self
                .calls
                .get(top)
                .map(|(caller, _)| &**caller)
                .filter(|_| !hole && items.next().is_some());
        }
        self.vars.get(name)?.value.as_ref()?.get(key)
    }

    /// Ends the call that began with `start` holes: its holes go, and a hole that `unset` made
    /// hides the call of the caller (bash).
    pub(crate) fn return_call(&mut self, start: usize) {
        drop(self.calls.pop());
        let made = self.funcname_holes.iter().skip(start).any(|&(_, hidden)| !hidden);
        let depth = self.calls.len();
        self.funcname_holes.retain(|&(hole, _)| hole < depth);
        self.funcname_holes.iter_mut().skip(start).for_each(|hole| hole.1 = true);
        if let Some(top) = depth.checked_sub(1).filter(|_| made) {
            self.funcname_holes.push((top, true));
        }
    }

    /// The elements of `FUNCNAME` or `BASH_SOURCE`, which come from the calls that run:
    /// the last call is element 0. `FUNCNAME` has none outside a function. `None` for another
    /// name.
    pub(crate) fn call_items(&self, name: &[u8]) -> Option<impl Iterator<Item = &[u8]>> {
        let files = match name {
            b"FUNCNAME" if !self.plain_funcname => false,
            b"BASH_SOURCE" => true,
            _ => return None,
        };
        let in_function = self.frames.iter().any(|frame| !frame.temporary);
        let shown = if files || in_function { self.calls.len() } else { 0 };
        let calls = self.calls.iter().enumerate().rev().take(shown);
        let calls = calls.filter(move |(depth, _)| {
            files || !self.funcname_holes.iter().any(|&(hole, _)| hole == *depth)
        });
        (!self.options.posix)
            .then(|| calls.map(move |(_, (caller, file))| if files { &**file } else { &**caller }))
    }

    /// The value of `EPOCHSECONDS` or `EPOCHREALTIME`, from the clock. `None` for another
    /// name.
    pub(crate) fn clock(&self, name: &[u8]) -> Option<Vec<u8>> {
        let real = match name {
            b"EPOCHSECONDS" => false,
            b"EPOCHREALTIME" => true,
            _ => return None,
        };
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let mut text = now.as_secs().to_string();
        if real {
            text = format!("{text}.{:06}", now.subsec_micros());
        }
        (!self.options.posix).then(|| text.into_bytes())
    }

    /// Removes the variable `name`. An error when it is read-only.
    pub(crate) fn unset_var(&mut self, name: &[u8]) -> Result<(), Refused> {
        if policy::variable(self, name) {
            return Err(Refused::protected());
        }
        if self.vars.get(name).is_some_and(|var| var.readonly) {
            return Err(Refused::read_only());
        }
        drop(self.vars.remove(name));
        self.var_changed(name);
        Ok(())
    }

    /// Makes the variable `name` local to the function that runs, if one does: not set, and exported
    /// when the hidden one is. A local of a variable that an assignment before the command set keeps
    /// its value and export.
    pub(crate) fn make_local(&mut self, name: &[u8]) -> Result<(), Refused> {
        // A read-only local of a caller is hidden by this function's own local, as in bash.
        let caller_local =
            self.frames.iter().any(|f| f.vars.iter().any(|(local, _)| local == name));
        let Some(at) = self.frames.iter().rposition(|frame| !frame.temporary) else {
            return Ok(());
        };
        // The scopes above the function's are of assignments before this command. They give up the
        // variable, so that they put nothing back over the local; the lowest has the oldest value.
        let mut assigned = None;
        for scope in self.frames.iter_mut().skip(at + 1).rev() {
            if let Some(found) = scope.vars.iter().position(|(local, _)| local == name) {
                assigned = Some((scope.vars.remove(found).1, scope.getopts));
            }
        }
        let Some(frame) = self.frames.get_mut(at) else {
            return Ok(());
        };
        if frame.vars.iter().any(|(local, _)| local == name) {
            return Ok(());
        }
        if let Some((hidden, getopts)) = assigned {
            if name == b"OPTIND" {
                frame.getopts = getopts;
            }
            frame.vars.push((name.to_vec(), hidden));
            return Ok(());
        }
        let old = self.vars.get(name);
        if old.is_some_and(|var| var.readonly) && !caller_local {
            return Err(Refused::read_only());
        }
        let new = Var { exported: old.is_some_and(|var| var.exported), ..Var::default() };
        frame.vars.push((name.to_vec(), self.vars.insert(name.to_vec(), new)));
        if name == b"OPTIND" {
            frame.getopts = Some(std::mem::replace(&mut self.getopts, (1, 0)));
        }
        self.var_changed(name);
        Ok(())
    }

    /// Puts back the variable `name` as it was before an assignment before a command.
    pub(crate) fn restore_var(&mut self, name: &[u8], old: Option<Var>) {
        match old {
            Some(var) => drop(self.vars.insert(name.to_vec(), var)),
            None => drop(self.vars.remove(name)),
        }
        self.var_changed(name);
    }

    /// The command search results are void when `PATH` changes (XCU 2.9.1.4). The flag of the
    /// locale follows `LC_ALL`, `LC_CTYPE` and `LANG`.
    fn var_changed(&mut self, name: &[u8]) {
        if name == b"PATH" {
            self.hash.clear();
        }
        if name == b"FUNCNEST" {
            // A value that is no number is no limit (bash).
            let text = String::from_utf8_lossy(self.var(name).unwrap_or_default());
            self.funcnest = text.trim().parse().unwrap_or(0);
        }
        if matches!(name, b"LC_ALL" | b"LC_CTYPE" | b"LANG") {
            // The first of the three that is not empty names the locale (POSIX XBD 8.2).
            let set = [&b"LC_ALL"[..], b"LC_CTYPE", b"LANG"].map(|var| self.var(var));
            let locale = set.into_iter().flatten().find(|value| !value.is_empty());
            // With none set the locale is C, as in bash.
            self.options.bytes = matches!(locale, None | Some(b"C" | b"POSIX"));
        }
    }

    /// Takes the variables of the environment `entries` (`name=value`) as exported variables.
    /// An entry with no `=` or with a name that is not valid is not a variable. Then sets the
    /// variables that dash sets at startup: `IFS` gets its default value, also when the
    /// environment has one (XCU 2.5.3), `OPTIND`, `PPID` and `PWD`, and the prompts that are not
    /// set.
    pub(crate) fn import_env<'a>(&mut self, entries: impl Iterator<Item = &'a [u8]>) {
        for entry in entries {
            let Some(at) = entry.iter().position(|&b| b == b'=') else {
                continue;
            };
            let (name, value) = entry.split_at(at);
            if is_name(name) {
                let value = Value::Scalar(value.get(1..).unwrap_or_default().to_vec());
                let var = Var { value: Some(value), exported: true, ..Var::default() };
                drop(self.vars.insert(name.to_vec(), var));
            }
        }
        // The flag of the locale and `FUNCNEST`, once at start.
        for name in [&b"LC_ALL"[..], b"LC_CTYPE", b"LANG", b"FUNCNEST"] {
            self.var_changed(name);
        }
        let pwd = match self.var(b"PWD") {
            Some(pwd) if sys::is_cwd(pwd) => pwd.to_vec(),
            _ => sys::cwd().unwrap_or_default(),
        };
        self.cwd.clone_from(&pwd);
        let ppid = sys::ppid().to_string().into_bytes();
        for (name, value) in [
            (&b"IFS"[..], DEFAULT_IFS.to_vec()),
            (b"OPTIND", b"1".to_vec()),
            (b"PPID", ppid),
            (b"PWD", pwd),
        ] {
            // At startup no variable is read-only, so these assignments can not fail.
            drop(self.set_var(name, value));
        }
        for (name, value) in [(&b"PS1"[..], sys::default_ps1()), (b"PS2", b"> "), (b"PS4", b"+ ")] {
            if self.var(name).is_none() {
                drop(self.set_var(name, value.to_vec()));
            }
        }
    }

    /// Sets `UID` and `EUID` of bash to the users of the process, whatever the environment says.
    /// Not read-only as in bash, so that a POSIX script can assign them. Not for posix mode.
    pub(crate) fn set_user_ids(&mut self) {
        for (name, id) in [&b"UID"[..], b"EUID"].into_iter().zip(sys::user_ids()) {
            let value = Value::Scalar(id.to_string().into_bytes());
            self.vars.entry(name.to_vec()).or_default().value = Some(value);
        }
    }

    /// The environment of a child: `name=value` for each exported scalar (not an array, as in bash).
    /// Made before the fork, so that the child allocates nothing.
    pub(crate) fn environment(&self) -> Vec<CString> {
        let entries = self.vars.iter().filter(|(_, var)| var.exported);
        entries
            .filter_map(|(name, var)| {
                let Some(Value::Scalar(value)) = &var.value else { return None };
                let mut entry = name.clone();
                entry.push(b'=');
                entry.extend_from_slice(value);
                CString::new(entry).ok()
            })
            .collect()
    }

    /// The value of the parameter `name` (XCU 2.5): a variable, a positional parameter or a
    /// special parameter. `None` when it is not set. `$@` and `$*` give the positional parameters
    /// joined with spaces; the field breaks of `"$@"` are made in `expand`.
    pub(crate) fn param(&self, name: &str) -> Option<Cow<'_, [u8]>> {
        let number = |n: &dyn Display| Some(Cow::Owned(n.to_string().into_bytes()));
        match name {
            "?" => number(&self.status),
            "#" => number(&self.positional.len()),
            "$" => number(&self.pid),
            "!" => self.last_bg.and_then(|pid| number(&pid)),
            "-" => Some(Cow::Owned(self.options.letters())),
            "0" => Some(Cow::Borrowed(&self.name)),
            "@" | "*" => Some(Cow::Owned(self.positional.join(&b' '))),
            _ if name.starts_with(|c: char| c.is_ascii_digit()) => {
                let index = name.parse::<usize>().ok()?.checked_sub(1)?;
                self.positional.get(index).map(|value| Cow::Borrowed(value.as_slice()))
            }
            _ => match self.clock(name.as_bytes()) {
                Some(time) => Some(Cow::Owned(time)),
                None => self.var(name.as_bytes()).map(Cow::Borrowed),
            },
        }
    }
}

/// Shell options (XCU 2.14 `set`).
#[derive(Debug, Default, Clone, Copy)]
#[expect(clippy::struct_excessive_bools, reason = "one flag per option of `set`")]
pub(crate) struct Options {
    pub(crate) allexport: bool,       // -a: each assigned variable is exported
    pub(crate) notify: bool,          // -b
    pub(crate) noclobber: bool,       // -C: `>` does not overwrite a file
    pub(crate) errexit: bool,         // -e
    pub(crate) noglob: bool,          // -f
    pub(crate) hashall: bool,         // -h
    pub(crate) interactive: bool,     // -i
    pub(crate) monitor: bool,         // -m
    pub(crate) noexec: bool,          // -n
    pub(crate) nounset: bool,         // -u: the expansion of an unset parameter is an error
    pub(crate) verbose: bool,         // -v
    pub(crate) xtrace: bool,          // -x
    pub(crate) pipefail: bool,        // -o pipefail: has no letter, as in dash
    pub(crate) ignoreeof: bool,       // -o ignoreeof: interactive only
    pub(crate) nolog: bool,           // -o nolog: interactive only
    pub(crate) vi: bool,              // -o vi: interactive only
    pub(crate) autocd: bool,          // AUTO_CD of zsh: interactive only
    pub(crate) autopushd: bool,       // AUTO_PUSHD of zsh: `cd` pushes the old folder
    pub(crate) pushdignoredups: bool, // PUSHD_IGNORE_DUPS of zsh
    pub(crate) pushdsilent: bool,     // PUSHD_SILENT of zsh: `pushd` and `popd` write nothing
    pub(crate) pushdminus: bool,      // PUSHD_MINUS of zsh: `-N` counts from the left
    pub(crate) pushdtohome: bool,     // PUSHD_TO_HOME of zsh: `pushd` alone goes to `HOME`
    pub(crate) login: bool,           // argv[0] starts with `-`, or `-l`: reads the profiles
    pub(crate) pure: bool,            // --pure: reads no startup file
    pub(crate) repl: bool,            // --repl: `[status N]` after each input
    pub(crate) posix: bool,           // --posix, `-o posix`, argv0 `sh`: no L2, L3 or `|>`
    pub(crate) nullglob: bool,        // shopt: a pattern with no match expands to nothing
    pub(crate) dotglob: bool,         // shopt: patterns also match names that start with `.`
    pub(crate) nocaseglob: bool,      // shopt: pattern components match without case
    pub(crate) extglob: bool,         // shopt: patterns have groups such as `@(a|b)`
    pub(crate) globstar: bool,        // shopt: a last `**` matches all names below
    pub(crate) failglob: bool,        // shopt: a glob with no match is an error
    pub(crate) nocasematch: bool,     // shopt: `case` and `[[` match without case
    pub(crate) lastpipe: bool,        // shopt: the last command of a pipeline runs in the shell
    pub(crate) guard: bool,           // -o guard: refuses a few destructive commands
    pub(crate) restricted: bool,      // -r: restricted mode, which only the start turns on
    pub(crate) bytes: bool,           // the locale is C or POSIX: a character is a byte
}

/// One option of `set` (XCU 2.14).
struct Opt {
    name: &'static str,
    letter: Option<u8>,

    /// The field that holds the option. `None` for a name that `set -o` lists, as dash does, but
    /// that psh does not have: it is always off and `set -o` of it is an error.
    flag: Option<fn(&mut Options) -> &mut bool>,

    /// False for an option that `set -o` does not list.
    listed: bool,
}

macro_rules! opt {
    ($name:literal, $letter:expr, $field:ident) => {
        Opt { name: $name, letter: $letter, flag: Some(|o| &mut o.$field), listed: true }
    };
    ($name:literal) => {
        Opt { name: $name, letter: None, flag: None, listed: true }
    };
}

/// The options in the order that `set -o` lists them, as dash does. `$-` shows the letters in the
/// reverse order, as dash does.
const OPTS: &[Opt] = &[
    opt!("errexit", Some(b'e'), errexit),
    opt!("noglob", Some(b'f'), noglob),
    opt!("ignoreeof", None, ignoreeof),
    opt!("interactive", Some(b'i'), interactive),
    opt!("monitor", Some(b'm'), monitor),
    opt!("noexec", Some(b'n'), noexec),
    opt!("stdin"),
    opt!("xtrace", Some(b'x'), xtrace),
    opt!("verbose", Some(b'v'), verbose),
    Opt { listed: false, ..opt!("hashall", Some(b'h'), hashall) },
    opt!("vi", None, vi),
    opt!("emacs"),
    opt!("noclobber", Some(b'C'), noclobber),
    opt!("allexport", Some(b'a'), allexport),
    opt!("notify", Some(b'b'), notify),
    opt!("nounset", Some(b'u'), nounset),
    opt!("nolog", None, nolog),
    opt!("pipefail", None, pipefail),
    opt!("debug"),
    opt!("posix", None, posix),
    opt!("guard", None, guard),
    Opt { listed: false, ..opt!("restricted", Some(b'r'), restricted) },
    Opt { listed: false, ..opt!("autocd", None, autocd) },
    Opt { listed: false, ..opt!("autopushd", None, autopushd) },
    Opt { listed: false, ..opt!("pushdignoredups", None, pushdignoredups) },
    Opt { listed: false, ..opt!("pushdsilent", None, pushdsilent) },
    Opt { listed: false, ..opt!("pushdminus", None, pushdminus) },
    Opt { listed: false, ..opt!("pushdtohome", None, pushdtohome) },
    Opt { listed: false, ..opt!("nullglob", None, nullglob) },
    Opt { listed: false, ..opt!("dotglob", None, dotglob) },
    Opt { listed: false, ..opt!("nocaseglob", None, nocaseglob) },
    Opt { listed: false, ..opt!("extglob", None, extglob) },
    Opt { listed: false, ..opt!("globstar", None, globstar) },
    Opt { listed: false, ..opt!("failglob", None, failglob) },
    Opt { listed: false, ..opt!("nocasematch", None, nocasematch) },
    Opt { listed: false, ..opt!("lastpipe", None, lastpipe) },
];

impl Options {
    /// Turns the option `letter` on or off. False when there is no such option.
    pub(crate) fn set(&mut self, letter: u8, on: bool) -> bool {
        self.set_where(|opt| opt.letter == Some(letter), on)
    }

    /// Turns the option called `name` on or off (`set -o name`). False when there is no such option.
    pub(crate) fn set_named(&mut self, name: &[u8], on: bool) -> bool {
        // emacs is the keymap when vi is off; `set -o` lists it off, as dash does.
        if name == b"emacs" && on {
            self.vi = false;
            return true;
        }
        self.set_where(|opt| opt.name.as_bytes() == name, on)
    }

    fn set_where(&mut self, found: impl Fn(&Opt) -> bool, on: bool) -> bool {
        match OPTS.iter().find(|opt| found(opt)) {
            // `set` can keep restricted mode on, and changes it in no other way.
            Some(Opt { name: "restricted", .. }) => on && self.restricted,
            // It stays off, and `policy::settle` says so.
            Some(Opt { name: "allexport", .. }) if on && policy::deny(self, "allexport") => true,
            Some(Opt { flag: Some(flag), .. }) => {
                *flag(self) = on;
                true
            }
            // An option that psh does not have is off, so `set +o name` (the output of `set +o`)
            // is accepted.
            Some(_) => !on,
            None => false,
        }
    }

    /// True when the option called `name` is on.
    pub(crate) fn is_on(mut self, name: &[u8]) -> bool {
        let found = OPTS.iter().find(|opt| opt.name.as_bytes() == name);
        found.and_then(|opt| opt.flag).is_some_and(|flag| *flag(&mut self))
    }

    /// True when a pattern can have groups. Posix mode turns them off.
    pub(crate) const fn extended(&self) -> bool {
        self.extglob && !self.posix
    }

    /// The names that `set -o` lists.
    pub(crate) fn names() -> impl Iterator<Item = &'static str> {
        OPTS.iter().filter(|opt| opt.listed).map(|opt| opt.name)
    }

    /// The lines of `set -o` (`commands` false) or of `set +o` (`commands` true).
    pub(crate) fn table(mut self, commands: bool) -> String {
        let mut out = if commands { String::new() } else { "Current option settings\n".to_owned() };
        for opt in OPTS {
            let on = opt.flag.is_some_and(|flag| *flag(&mut self));
            // These are listed only when on: the table of a default shell stays dash's (own cases).
            let shown = match opt.name {
                "posix" | "guard" | "restricted" => on,
                _ => opt.listed,
            };
            if !shown {
                continue;
            }
            let name = opt.name;
            let line = if commands {
                format!("set {}o {name}\n", if on { '-' } else { '+' })
            } else {
                format!("{name:<16}{}\n", if on { "on" } else { "off" })
            };
            out.push_str(&line);
        }
        out
    }

    /// The letters of the options that are on, as `$-` shows them.
    fn letters(mut self) -> Vec<u8> {
        let mut letters = Vec::new();
        for opt in OPTS.iter().rev() {
            if let (Some(letter), Some(flag)) = (opt.letter, opt.flag)
                && *flag(&mut self)
            {
                letters.push(letter);
            }
        }
        letters
    }
}

/// A change of control flow that stops the commands after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flow {
    /// The shell exits with this status.
    Exit(u8),

    /// `break n`: stops `n` loops. `n` is at least 1 and at most the loop depth.
    Break(u32),

    /// `continue n`: stops `n - 1` loops and starts the next pass of the one after them.
    Continue(u32),

    /// `return n`: the function call ends with status `n`. Outside a function the shell exits, as
    /// in dash.
    Return(u8),

    /// An error of a special built-in: the shell exits with this status, unless `command` runs the
    /// built-in or the shell is interactive (XCU 2.8.1).
    Error(u8),

    /// An expansion, assignment or syntax error, also in the text of `eval` or `.`: a
    /// non-interactive shell exits with this status, also under `command`, which removes only the
    /// special built-in properties (XCU 2.8.1). An interactive shell reads the next command.
    Fatal(u8),

    /// A glob with no match under `failglob`: the rest of the complete command does not run, and
    /// the shell, also a script, goes on with the next one and status 1 (bash).
    Discard,

    /// Too many levels of shell code: as [`Self::Fatal`] with status 1, but the files of `.` end too,
    /// because each level that went on could go down again.
    TooDeep,
}

/// The result of running a command: its exit status, or a change of control flow.
pub(crate) type Exec = Result<u8, Flow>;

/// The exit status of a forked child that ran `result`. A `break` or `continue` ends the child
/// with the status of that built-in, 0, as in dash.
pub(crate) const fn child_status(result: Exec) -> u8 {
    match result {
        Ok(status)
        | Err(
            Flow::Exit(status) | Flow::Return(status) | Flow::Error(status) | Flow::Fatal(status),
        ) => status,
        Err(Flow::Break(_) | Flow::Continue(_)) => 0,
        Err(Flow::Discard | Flow::TooDeep) => 1,
    }
}

/// Set by `--json-errors`: the errors of the shell are JSON lines. A global, because
/// [`report`] has no shell.
pub(crate) static JSON_ERRORS: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_json_errors() {
    JSON_ERRORS.store(true, Ordering::Relaxed);
}

/// With the feature `test-hooks`, `PSH_TEST_PAUSE` with the name of a place holds the shell there for 200 ms, so
/// that a test meets a race each time.
pub(crate) fn pause(place: &str) {
    let named = || std::env::var_os("PSH_TEST_PAUSE").is_some_and(|name| name == place);
    if cfg!(feature = "test-hooks") && named() {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Writes `psh: line N: message`, or its JSON line, to standard error. `offset` is a byte offset
/// into `src`.
pub(crate) fn report(src: &str, offset: usize, message: impl Display) {
    write_report(position(src, offset), 0, message);
}

/// True while a built-in runs without its special properties (`command`, `builtin`): its errors
/// do not end the shell.
static SOFT: AtomicBool = AtomicBool::new(false);

/// Runs `body` with the errors of the special built-ins that do not end the shell.
pub(crate) fn soft<T>(body: impl FnOnce() -> T) -> T {
    let before = SOFT.swap(true, Ordering::Relaxed);
    let result = body();
    SOFT.store(before, Ordering::Relaxed);
    result
}

/// [`report`] for an error that ends the shell with `status`: the JSON line has it.
pub(crate) fn report_ending(src: &str, offset: usize, status: u8, message: impl Display) {
    let status = if SOFT.load(Ordering::Relaxed) { 0 } else { status };
    write_report(position(src, offset), status, message);
}

/// Writes the error and gives the exit of a non-interactive shell (XCU 2.8.1).
pub(crate) fn fatal<T>(src: &str, offset: usize, message: impl Display) -> Result<T, Flow> {
    report_ending(src, offset, 2, message);
    Err(Flow::Fatal(2))
}

/// Ok when the stack has room for one more level of shell code. Else the error is of the function that
/// runs, or of the command `name`. With no name, the command that ends writes it.
#[inline]
pub(crate) fn deeper(sh: &Shell, src: &str, offset: usize, name: Option<&[u8]>) -> Exec {
    if !sys::stack_is_low() {
        return Ok(0);
    }
    if name.is_some() { ran_out(sh, src, offset, name) } else { Err(Flow::TooDeep) }
}

/// The error of a check that found the stack too low.
#[cold]
pub(crate) fn ran_out(sh: &Shell, src: &str, offset: usize, name: Option<&[u8]>) -> Exec {
    // A sourced file has a call too, with a name of its own.
    let function = sh.calls.last().map(|call| &*call.0).filter(|&f| sh.functions.contains_key(f));
    too_deep(src, offset, function.or(name).unwrap_or(&sh.name), "")
}

/// Stops a command before it uses a value that is not right, because the stack ran out in its expansion.
pub(crate) fn enough_stack() -> Result<(), Flow> {
    if STACK_RAN_OUT.get() { Err(Flow::TooDeep) } else { Ok(()) }
}

/// Writes the error of too many levels; `why` follows the text. `command` does not soften it.
#[cold]
pub(crate) fn too_deep(src: &str, offset: usize, name: &[u8], why: &str) -> Exec {
    STACK_RAN_OUT.set(false);
    let name = String::from_utf8_lossy(name);
    write_report(position(src, offset), 1, format_args!("{name}: recursion too deep{why}"));
    Err(Flow::TooDeep)
}

/// [`report`] for a caller that has no offset.
pub(crate) fn report_line(line: usize, message: impl Display) {
    write_report((line, 0), 0, message);
}

/// Writes the error with the `status` that the command or the shell ends with, whatever runs it.
pub(crate) fn write_report((line, column): (usize, usize), status: u8, message: impl Display) {
    // The error of a stack that ran out is written once, by the command that ends.
    if STACK_RAN_OUT.get() {
        return;
    }
    let kind = if sys::HINTED.swap(false, Ordering::Relaxed) { "limit" } else { "exec" };
    if !policy::is_denied() && !json_error(kind, (line, column), "", status, &message) {
        // A diagnostic that can not be written has nowhere else to go.
        let text = format!("psh: line {line}: {message}\n");
        drop(io::stderr().write_all(&lines_for(2, text.as_bytes())));
    }
}

/// The line and the column in bytes, both from 1, of the byte `offset` of `src`.
pub(crate) fn position(src: &str, offset: usize) -> (usize, usize) {
    let before = src.get(..offset).unwrap_or(src);
    let start = before.rfind('\n').map_or(0, |newline| newline + 1);
    (before.matches('\n').count() + 1, before.len() - start + 1)
}

/// With `--json-errors`, the error line of `message`, with its newline. A column or a status
/// of 0 is not known.
pub(crate) fn json_line(
    kind: &str,
    (line, column): (usize, usize),
    command: &str,
    status: u8,
    message: impl Display,
) -> Option<String> {
    let message = message.to_string();
    let error = json!({"col": column, "command": command, "kind": kind, "line": line,
        "message": message.trim_end(), "status": status, "type": "error"});
    JSON_ERRORS.load(Ordering::Relaxed).then(|| format!("{error}\n"))
}

/// With `--json-errors`, writes one error line and gives true.
pub(crate) fn json_error(
    kind: &str,
    at: (usize, usize),
    command: &str,
    status: u8,
    message: impl Display,
) -> bool {
    let line = json_line(kind, at, command, status, message);
    // One write, so that the lines of the commands of a pipeline do not mix.
    line.inspect(|line| drop(io::stderr().write_all(line.as_bytes()))).is_some()
}

/// The error of the run, or of a command, that `--timeout` or `--cmd-timeout` ended.
pub(crate) fn report_timeout(at: (usize, usize), command: &str) {
    report_limit("timeout", at, command, 124, "timeout");
}

/// The error of a limit: a JSON line of the kind `kind`, or the message.
pub(crate) fn report_limit(
    kind: &str,
    at: (usize, usize),
    command: &str,
    status: u8,
    message: &str,
) {
    if !json_error(kind, at, command, status, message) {
        drop(writeln!(io::stderr(), "psh: {message}"));
    }
}

/// The `status` line of a failure under `set -e` that ends the shell. The end of a subshell
/// writes none.
pub(crate) fn json_exit(sh: &Shell, src: &str, offset: usize, command: &str, status: u8) {
    if sh.pid == sys::pid() {
        let message = format_args!("exit status {status}");
        json_error("status", position(src, offset), command, status, message);
    }
}
