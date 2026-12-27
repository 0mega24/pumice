//! Restricted mode: the triggers, the checks of the policy files, the selection and the refusals.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{PSH, TempDir, stderr, stdout};
#[cfg(feature = "test-hooks")]
use landlock::{CompatLevel, Compatible as _, Ruleset, RulesetAttr as _, Scope};
#[cfg(feature = "test-hooks")]
use std::os::unix::net::UnixDatagram;
use std::os::unix::process::CommandExt as _;
use std::process::Command;

/// The layers but Landlock, off: the rows of another subject need no kernel feature for them.
const OPEN: &str = "seccomp='off',net=true,tmp='shared'";

/// `a` is selected by name only; `any` always matches. Both can be interactive. The rows of the
/// shell rules turn Landlock off, so that the kernel can not hide a construct that the shell lets
/// run.
const BOTH: &str = "profile.a={interactive=true,layers={$OPEN}}\n\
    profile.any={match={},interactive=true,layers={landlock='off',$OPEN}}";

/// A profile that reads in `in` and writes in `out`; each has a link to `deny`. It permits `cat`.
#[cfg(feature = "test-hooks")]
const PATHS: &str = "$ mkdir in out deny; echo data >in/data; >out/f; echo 'touch marker' >s; \
    ln -s ../deny in/link; ln -s ../deny out/link; ln -s ../marker out/dangling; echo \"profile.p=\
    {match={},paths={read=['$PWD/in'],write=['$PWD/out']},env={set={HOME='$PWD',PATH='$PATH'}},\
    layers={landlock='off',$OPEN},commands=[{path='$(command -v cat)'}]}\" >restricted.toml";

/// A profile that permits `tool` with three argument lists; `q` has pipelines too. `other` is listed
/// nowhere, and `link` is `tool` under another name.
#[cfg(feature = "test-hooks")]
const TOOL: &str = "$ mkdir bin; printf '#!/bin/sh\\necho ran \"$@\"\\n' >bin/tool; \
    printf '#!/bin/sh\\n>marker\\n' >bin/other; chmod 755 bin/*; ln -s tool bin/link; ln -s bin/tool .; \
    t=\"{path='$PWD/bin/tool'\"; c=\"match={},layers={landlock='off',$OPEN},env={set={PATH='$PWD/bin'}},commands=[$t},\
    $t,args=['--server','*']},$t,args=['-v','a?c']},$t,args=['@(x)']}]\"; \
    echo \"profile.p={$c}\nprofile.q={$c,pipes=true}\" >restricted.toml";

/// `p` reads in `in` and the libraries and writes in `out`; `off` and `best` differ in the layer
/// only. It permits `cat`, `touch` and `tool`, which is in no listed folder; the `sh` that runs it
/// is in one. A command line that names a folder or a device opens nothing.
#[cfg(feature = "test-hooks")]
const LAYER: &str = "$ mkdir in out; echo data >in/data; echo hidden >deny; echo file >f; ln -s ../deny in/link; \
    echo 'echo ran' >s; printf '#!%s\\necho ran\\n' $(command -v sh) >tool; chmod 755 tool; \
    c=\"match={},env={set={PATH='$PATH'}},paths={read=['/nix/store','$PWD/in','$PWD/f'],\
    write=['$PWD/out']},commands=[{path='$(command -v cat)',args=['*']},\
    {path='$(command -v touch)',args=['*']},{path='$PWD/tool'},{path='$PWD'},{path='/dev/null'}]\"; \
    echo \"profile.p={$c,layers={landlock='required',$OPEN}}\nprofile.off={$c,layers={landlock='off',$OPEN}}\n\
    profile.best={$c,layers={landlock='best-effort',$OPEN}}\" >restricted.toml";

/// `tool` is a copy of `bash` in four folders: `in`, which is only read, `in/w` below it and `out`,
/// which are written, and `outx`; `link` and `git-x` are links to it. `p` permits programs that start
/// others, `x` has `outx` in `paths.exec` too, and `f` the script `in/three`, whose interpreter is
/// `in/tool`. The interpreter of `two` is the script `one`, the one of `rel` depends on the current
/// folder, and the one of `dull` is `plain`, which is not executable.
#[cfg(feature = "test-hooks")]
const EXEC: &str = "$ mkdir -p in/w out outx; for d in in in/w out outx; do cp \"$(command -v bash)\" $d/tool; \
    ln -s tool $d/link; ln -s tool $d/git-x; done; printf '#! %s\\necho ran\\n' \"$(command -v sh)\" >one; \
    echo \"#!$PWD/one\" >two; echo '#!in/tool' >rel; echo : >plain; echo \"#!$PWD/plain\" >dull; \
    printf '#!%s\\necho ran\\n' \"$PWD/in/tool\" >in/three; chmod 755 one two rel dull in/three; \
    c=\"match={},env={set={PATH='$PATH',HOME='$PWD',GIT_CONFIG_NOSYSTEM='1'}},commands=[{path='$PWD/two'},{path='$PWD/rel'},\
    {path='$PWD/plain'},{path='$PWD/dull'}$(for p in env sh git; do printf \",{path='%s',args=['*']}\" \"$(command -v $p || echo /none)\"; done)],\
    layers={$OPEN},paths={read=[$LIBS,'$PWD/in'],write=['$PWD/out','$PWD/in/w','/dev/null']\"; \
    echo \"profile.p={$c}}\nprofile.x={$c,exec=['$PWD/outx']}}\nprofile.f={$c,exec=['$PWD/in/three']}}\" >restricted.toml";

/// Each profile permits `bash`, `cat` and `touch`. `all` writes in `/tmp`; the others permit `psh`, which
/// can be a build in `/tmp`. `open` has no layer; `net`, `tmp` and `filter` (the value of a missing key)
/// have one each; `all` has each default.
#[cfg(feature = "test-hooks")]
const LAYERS: &str = "$ r=$LAYERS_DIR; c=\"match={},env={set={PATH='$PATH',PSH_TEST_POLICY_ROOT='$PWD',\
    XDG_RUNTIME_DIR='$r'}},paths={read=['/nix/store','$r/pumice']\"; \
    p=\"$(for p in bash cat touch; do printf \"{path='%s',args=['*']},\" $(command -v $p); done)\"; \
    a=\"$c,write=['/tmp']},commands=[$p]\"; c=\"$c},commands=[$p{path='$PSH',args=['*']}]\"; \
    o=\"landlock='off'\"; echo \"profile.open={$c,layers={$o,$OPEN}}\n\
    profile.net={$c,layers={$o,seccomp='off',tmp='shared'}}\n\
    profile.tmp={$c,layers={$o,seccomp='off',net=true}}\n\
    profile.filter={$c,layers={$o,net=true,tmp='shared'}}\nprofile.unix={$c,layers={tmp='shared'}}\n\
    profile.all={$a}\" >restricted.toml";

/// `a` lists a link, `b` a link in a folder, `c` a plain folder; all have Landlock off.
#[cfg(feature = "test-hooks")]
const LINK: &str = "$ mkdir r d; ln -s r l; ln -s ../r d/l; for p in a:l b:d/l c:r; do \
    printf \"profile.${p%%:*}={match={},paths={read=['$PWD/${p#*:}']},layers={landlock='off',$OPEN},\
    commands=[{path='$(command -v cat)',args=['*']}]}\\n\"; done >restricted.toml";

/// The folder in the real `/tmp` that the `LAYERS` profiles name. Jails of parallel runs can share a
/// process id, so the name has the time too.
fn layers_dir() -> &'static str {
    static DIR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        format!("/tmp/psh-layers-{}-{}", std::process::id(), now.expect("after 1970").as_nanos())
    })
}

/// Makes the folder of a row, which is `HOME` and the policy root. `files` is the text of
/// `restricted.toml`, empty for `BOTH`, or after `$ ` the `sh` commands that change the folder.
fn folder(files: &str) -> TempDir {
    let dir = TempDir::new();
    let (policy, setup) = files.strip_prefix("$ ").map_or((files, ""), |setup| ("", setup));
    let id = |flag| stdout(&common::run_with(Command::new("id").arg(flag))).trim().to_owned();
    let policy = if policy.is_empty() { BOTH } else { policy };
    let policy = policy.replace("$USER", &id("-un")).replace("$GROUP", &id("-gn"));
    let policy = policy.replace("$OPEN", OPEN);
    dir.file("restricted.toml", policy.as_bytes(), 0o644);
    dir.file(".pshrc", b"echo rc-was-read\n", 0o644);
    let setup = format!("umask 022; chmod 755 .; {setup}");
    let mut sh = Command::new("sh");
    sh.args(["-ec", &setup]).current_dir(&dir.0).env("OPEN", OPEN).env("PSH", PSH);
    sh.env("LAYERS_DIR", layers_dir());
    // Where `/lib` is a link, `/usr` has its target, and a user namespace hides that root owns the link.
    let mut libs = vec!["/nix/store", "/usr", "/lib", "/lib64"];
    libs.retain(|path| !std::path::Path::new(path).is_symlink());
    sh.env("LIBS", format!("'{}'", libs.join("','")));
    let made = common::run_with(&mut sh);
    assert!(made.status.success(), "{setup}: {}", stderr(&made));
    dir
}

/// The files, the command (`VAR=value` words, `argv[0]`, arguments, and after ` -c ` the script;
/// `TTY=1` gives a terminal as input, and `CWD=` another current folder), the exit status and a
/// part of the output.
type Row = (&'static str, &'static str, i32, &'static str);

fn check(row: Row) {
    check_with(row, None);
}

/// Like `check`, with `ssh` as `SSH_ORIGINAL_COMMAND`.
fn check_with((files, line, status, want): (&str, &str, i32, &str), ssh: Option<&str>) {
    let dir = folder(files);
    let (head, script) = line.split_once(" -c ").map_or((line, None), |(h, s)| (h, Some(s)));
    let (envs, argv): (Vec<_>, Vec<_>) = head.split(' ').partition(|word| word.contains('='));
    let mut command = Command::new(PSH);
    command.arg0(argv[0]).args(&argv[1..]).args(script.iter().flat_map(|s| ["-c", s]));
    command.env_remove("SSH_CONNECTION").env_remove("SSH_ORIGINAL_COMMAND").current_dir(&dir.0);
    command.env("HOME", &dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
    command.envs(envs.iter().filter_map(|env| env.split_once('=')));
    command.envs(ssh.map(|text| ("SSH_ORIGINAL_COMMAND", text)));
    if let Some(cwd) = envs.iter().find_map(|env| env.strip_prefix("CWD=")) {
        command.current_dir(cwd);
    }
    let pty = nix::pty::openpty(None, None).expect("open a pseudo-terminal");
    if envs.contains(&"TTY=1") {
        command.stdin(pty.slave);
    }
    common::adopt_orphans();
    let out = command.output().expect("psh must run");
    let (what, text) = (format!("{files:?} {line:?} {ssh:?}"), stdout(&out) + &stderr(&out));
    assert_eq!(out.status.code(), Some(status), "status of {what}: {text}");
    assert!(text.contains(want), "no {want:?} for {what}: {text}");
    assert!(!text.contains("rc-was-read") && !text.contains("hunter2"), "{what}: {text}");
    assert!(!dir.0.join("marker").exists(), "a refused construct ran: {what}: {text}");
}

/// Each script of a row does not run: its status is 1, the line names what is refused, and the
/// shell goes on.
#[cfg(feature = "test-hooks")]
#[test]
fn forbidden() {
    let rows: &[(&str, &[&str])] = &[
        ("a function definition", &["f() { :; }", "function f { :; }"]),
        ("an alias definition", &["alias t='touch marker'", "command alias -- a=b ll"]),
        ("eval", &["eval 'touch marker'", "command eval 'touch marker'"]),
        (".", &[". ./s"]),
        ("source", &["source ./s"]),
        ("exec", &["exec touch marker", "command exec touch marker", "exec >out/x"]),
        ("fc", &["fc -s"]),
        ("trap with an action", &["trap 'touch marker' EXIT", "trap 'touch marker' 0 INT"]),
        ("hash -p", &["hash -p /bin/true t"]),
        ("a subshell", &["(touch marker)", "(touch marker) >marker"]),
        ("command substitution", &["echo $(touch marker)", "x=`touch marker`", "echo $(<s)"]),
        ("command substitution", &["cat <<E\n$(touch marker)\nE", ">$(echo marker)"]),
        ("process substitution", &["cat <(touch marker)", "echo >(touch marker)"]),
        ("a command string", &["compgen -C 'touch marker'"]),
        ("a redirection of marker", &["echo >marker", "echo >>marker", "echo &>marker", ">marker"]),
        ("a redirection of marker", &[": >marker", "touch out/x >marker", "echo >|marker"]),
        ("a redirection of s", &["cat <s", "read x <s"]),
        ("a redirection of in/x", &["echo >in/x", "echo <>in/x"]),
        ("a redirection of out/", &["cat <out/x", "echo >out/../marker", "echo >out/dangling"]),
        (
            "a redirection of out/",
            &["echo >out/link/x", "echo >out/link/../marker", "echo >out/f/x"],
        ),
        ("a redirection of out/no", &["echo >out/no/../../marker"]),
        ("cd to ", &["cd /", "cd", "cd out", "cd in/..", "cd in/link", "cd -P in/link"]),
        ("cd to deny", &["CDPATH=.; cd deny"]),
        ("pushd to /", &["pushd /"]),
        ("a change of PATH", &["PATH=/x", "PATH=/x touch marker", "export PATH=/x", "export PATH"]),
        ("a change of PATH", &["unset PATH", "declare PATH=x", "printf -v PATH x", "((PATH=1))"]),
        ("a change of PATH", &["read PATH <<E\nx\nE", "getopts a PATH -a", "mapfile PATH <<E\nE"]),
        ("a change of PATH", &["for PATH in x; do touch marker; done", "echo $((PATH=1))"]),
        ("a change of PATH", &["declare -a PATH=(x)", "export PATH=(x)", "PATH+=x", "PATH[1]=x"]),
        ("a change of ENV", &["ENV=x", "typeset -x ENV"]),
        ("a change of IFS", &["readonly IFS", "unset 'IFS[0]'"]),
        ("a change of LD_X", &[": ${LD_X:=y}", "declare -i n; n=LD_X=1"]),
        ("an assignment before ", &["x=1 touch marker", "x=1 command touch marker"]),
        ("an assignment before touch", &["x+=1 unguarded touch marker"]),
        ("an export of x", &["export x=1", "command export x", "declare -x x=1", "typeset -rx x"]),
        ("an export of x", &["export x=(1)", "declare -x x=(1)"]),
        ("allexport", &["set -a", "set -o allexport", "setopt allexport", "shopt -os allexport"]),
    ];
    // The other variables that name a file or code.
    let names = "SHELL BASH_ENV HOME XDG_CONFIG_HOME XDG_DATA_HOME FPATH PROMPT_COMMAND FCEDIT \
        VISUAL EDITOR";
    let others =
        names.split_whitespace().map(|n| (None, format!("a change of {n}"), format!("{n}=x")));
    // Posix mode has its own error for each of these. The refusal comes first.
    let posix = [
        ("a function definition", "function f { :; }"),
        ("process substitution", "echo <(touch marker)"),
        ("hash -p", "hash -p /bin/true t"),
    ];
    let posix = posix.map(|(what, s)| (Some("--posix"), what.into(), s.into()));
    let rows =
        rows.iter().flat_map(|(what, all)| all.iter().map(|s| (None, (*what).into(), (*s).into())));
    let mut wrong = Vec::new();
    for (mode, what, script) in rows.chain(others).chain(posix) {
        let dir = folder(PATHS);
        let mut command = Command::new(PSH);
        command.arg0("rpsh").args(mode).args(["-c", &format!("{script}\necho s=$?")]);
        command.current_dir(&dir.0);
        command.env("HOME", &dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
        let out = common::run_with(&mut command);
        // The one line of the refusal.
        let (err, line) = (stderr(&out), format!("psh: restricted: {what}"));
        let refused = err.lines().count() == 1 && err.starts_with(&line);
        let ran = stdout(&out) != "s=1\n" || dir.0.join("marker").exists();
        if ran || !refused || !err.ends_with(" is not allowed\n") {
            wrong.push(format!("{mode:?} {script:?}: {:?} {:?}", stdout(&out), stderr(&out)));
        }
    }
    assert!(wrong.is_empty(), "not refused:\n{}", wrong.join("\n"));
}

#[cfg(feature = "test-hooks")]
#[test]
fn allowed() {
    const JSON: &str = r#""kind":"restricted","line":2,"message":"eval is not allowed","status":1"#;
    const DEEP: &str = "psh: line 1: command: recursion too deep";
    let rows: &[Row] = &[
        (PATHS, "rpsh -c echo ok 2>&1; cat <<E <&0\nhere\nE", 0, "ok\nhere"),
        (PATHS, "rpsh -c cat <in/data >out/a; echo b >>out/a; echo <>out/a; echo ok", 0, "ok"),
        (PATHS, "rpsh -c cd in; read x <data; y=$x; pushd . >&2; echo $y ${PWD##*/}", 0, "data in"),
        ("", "rpsh -c x=1 :; y=2 read z <<E\nv\nE\necho $x$z", 0, "1v"),
        ("", "rpsh -c unset x; trap '' 2; trap - 2; echo; alias ll", 1, "\npsh: line 1: alias: ll"),
        (PATHS, "rpsh --trace-fd 2 -c export PATH=x", 1, r#""status":1"#),
        ("", "rpsh --trace marker -c :", 1, "psh: restricted: --trace is not allowed"),
        ("", "psh --trace marker --restricted -c :", 1, "restricted: --trace is not allowed"),
        ("", "rpsh --json-errors -c :\neval x", 1, JSON),
        // Functions, `eval` and `.` are refused, so only the code of one line can be too deep.
        ("", "rpsh -c ulimit -Ss 512; command{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,} :", 1, DEEP),
        ("", "rpsh --ctl query", 1, "psh: restricted: --ctl is not allowed"),
    ];
    rows.iter().copied().for_each(check);
    let files = PATHS.replace("set={", "keep=['PSH_TEST_FORK_FAILS'],set={");
    let line = "PSH_TEST_FORK_FAILS=1-99 rpsh -c cat <in/data; echo no";
    check_with((&files, line, 254, "psh: line 1: fork: Resource"), None);
}

#[cfg(feature = "test-hooks")]
#[test]
fn policy() {
    const ON: &str = "restricted      on";
    const JSON: &str = r#""kind":"restricted","line":0,"message":"no profile `z`","status":1"#;
    const FULL: &str = r#"
        [profile.b]
        match = { user = ["$USER"], group = ["$GROUP"], ssh = false, tty = false, ssh_command = false }
        commands = [{ path = "/usr/bin/rsync", args = ["--server", "*"] }, { path = "/bin/true" }]
        paths = { read = ["/srv/data"], write = ["/tmp"] }
        env = { keep = ["LANG"], set = { PATH = "/usr/bin" } }
        pipes = false
        layers = { landlock = "required", seccomp = "default", net = true, tmp = "shared" }
        [profile.c]
        layers = { landlock = "off", seccomp = "off", net = true, tmp = "shared" }
        [profile.d]
        layers = { landlock = "best-effort", net = false, tmp = "private" }
    "#;
    // No profile of these is interactive, so the refusal names the one that is selected.
    const ORDER: &str = "$ echo profile.z.match.ssh=true >restricted.toml; mkdir restricted.d; \
        for n in 9 10; do echo \"profile.p$n.match={}\" >restricted.d/$n.toml; done";
    const NAMED: &str = "profile.m.match={}\nprofile.a={}\nprofile.b={}";
    const SSH: &str = "profile.t.match.ssh=true\nprofile.f.match.ssh=false";
    const SCRIPT: &str = "$ echo 'echo $-' >s; chmod +x s; echo \"profile.a={match={},\
        commands=[{path='$PWD/s'}],layers={$OPEN}}\" >restricted.toml";
    let rows: &[Row] = &[
        ("", "psh --pure -c set -r", 2, "Illegal option -r"),
        ("", "psh --restricted -c set -o", 0, ON),
        ("", "psh --profile a -c set -o", 0, ON),
        ("", "rpsh -a -c echo $-", 0, "r\n"),
        ("", "rpsh -c echo $-", 0, "r"),
        ("", "/bin/rpsh-a -c echo $-", 0, "r"),
        ("", "-rpsh -c echo $-", 0, "r"),
        ("", "psh --profile", 2, "--profile: needs a name"),
        ("", "psh --profile a --profile a -c :", 2, "--profile: given twice"),
        ("", "rpsh -c set +r; echo no", 1, "set: restricted mode can not be turned off"),
        ("", "rpsh -c set -r; command set +o restricted; echo $? $-", 0, "1 r"),
        ("", "rpsh -c plugin list", 2, "plugin: off in restricted mode"),
        // The open of a pipe with no writer does not end.
        ("$ mkfifo p", "rpsh -c history import bash p", 2, "history: off in restricted mode"),
        ("", "rpsh -i -c lua 'x=1'", 2, "lua: off in restricted mode"),
        // A file that is not a program runs in a new shell.
        (SCRIPT, "rpsh -c ./s", 0, "r\n"),
        ("", "psh --json-errors --profile z -c :", 1, JSON),
        ("$ mkdir restricted.d; mv *.toml restricted.d; >restricted.d/x~", "rpsh -c :", 0, ""),
        ("$ rm restricted.toml", "rpsh -c :", 1, ": no policy file"),
        ("", "PSH_TEST_POLICY_ROOT=none rpsh -c :", 1, "none: no policy file"),
        (
            "",
            "PSH_TEST_POLICY_ROOT=restricted.toml/x rpsh -c :",
            1,
            "restricted.toml/x: Not a directory",
        ),
        ("$ chmod g+w *.toml", "rpsh -c :", 1, "restricted.toml: writable by group or others"),
        ("$ chmod o+w *.toml", "rpsh -c :", 1, "restricted.toml: writable by group or others"),
        ("$ chmod g+w .", "rpsh -c :", 1, ": writable by group or others"),
        ("$ mkdir -m 757 restricted.d", "rpsh -c :", 1, "restricted.d: writable"),
        ("$ mv *.toml x; ln -s x restricted.toml", "rpsh -c :", 1, "toml: a symbolic link"),
        ("$ mkdir x; ln -s x restricted.d", "rpsh -c :", 1, "restricted.d: a symbolic link"),
        ("$ ln -s . x", "PSH_TEST_POLICY_ROOT=x rpsh -c :", 1, "x: a symbolic link"),
        ("$ rm *.toml; mkfifo restricted.toml", "rpsh -c :", 1, "toml: not a regular file"),
        ("$ >restricted.d", "rpsh -c :", 1, "restricted.d: not a folder"),
        ("$ mkdir restricted.d; cp *.toml restricted.d", "rpsh -c :", 1, "toml: line 1: profile"),
        (FULL, "rpsh -c echo ran", 0, "ran"),
        ("profile.a.env.set.A=hunter2", "rpsh -c :", 1, "toml: line 1: not valid TOML"),
        ("x=1", "rpsh -c :", 1, "line 1: unknown key"),
        ("profile.a.pipes=true\nprofile.a.layers.x=1", "rpsh -c :", 1, "line 2: unknown key"),
        ("profile.a.commands=[{args=[]}]", "rpsh -c :", 1, "no `path`"),
        ("profile.a=1", "rpsh -c :", 1, "not a table"),
        ("profile.a.interactive='no'", "rpsh -c :", 1, "not a boolean"),
        ("profile.a.match.user='x'", "rpsh -c :", 1, "not a list"),
        ("profile.a.env.set.A=1", "rpsh -c :", 1, "not a string"),
        ("profile.a.paths.read=['x']", "rpsh -c :", 1, "not an absolute path"),
        // A link that the user can change must not choose what a listed path opens.
        (LINK, "rpsh -c :", 1, "/l: a symbolic link"),
        (LINK, "rpsh-b -c :", 1, "/d/l: a symbolic link"),
        (LINK, "rpsh-c -c :", 0, ""),
        ("profile.a.layers.landlock='on'", "rpsh -c :", 1, "not off, best-effort or required"),
        ("profile.a.layers.tmp='on'", "rpsh -c :", 1, "not private or shared"),
        ("profile.a.layers.seccomp='strict'", "rpsh -c :", 1, "line 1: unknown seccomp list"),
        (ORDER, "SSH_CONNECTION=x rpsh", 1, "`z`"),
        (ORDER, "rpsh", 1, "`p10`"),
        ("profile.b.match={}\nprofile.a.match={}", "rpsh", 1, "`b`"),
        (NAMED, "rpsh-a", 1, "`a`"),
        (NAMED, "rpsh-a --profile b", 1, "`b`"),
        ("profile.a={}", "rpsh", 1, "no profile matches"),
        ("profile.x.match.user=['x']\nprofile.u.match.user=['x','$USER']", "rpsh", 1, "`u`"),
        ("profile.x.match.group=[]\nprofile.g.match.group=['$GROUP']", "rpsh", 1, "`g`"),
        (SSH, "SSH_CONNECTION=x rpsh --clean-env", 1, "`t`"),
        (SSH, "rpsh", 1, "`f`"),
        ("profile.t.match.tty=true", "TTY=1 rpsh", 1, "`t`"),
        ("profile.c.match.ssh_command=true", "SSH_ORIGINAL_COMMAND=x rpsh -i", 1, "`c`"),
        ("profile.x.match={ssh=true,tty=true}", "SSH_CONNECTION=x rpsh", 1, "no profile matches"),
        // A profile that is not interactive needs a command or a script.
        (NAMED, "rpsh -s", 1, "profile `m` is not interactive"),
        (NAMED, "rpsh -i -c :", 1, "profile `m` is not interactive"),
        (
            "$ echo \"profile.m={match={},paths={read=['$PWD']},layers={$OPEN}}\" >*.toml; \
             echo 'echo ran' >s",
            "rpsh s",
            0,
            "ran",
        ),
        ("", "rpsh", 0, ""),
    ];
    rows.iter().copied().for_each(check);
}

#[cfg(feature = "test-hooks")]
#[test]
fn programs() {
    const ENV: &str = "$ ln -s \"$(command -v printenv)\" .; c=\"layers={landlock='off',$OPEN},\
        commands=[{args=['*'],path='$(command -v printenv)'}]\"; echo \"profile.none={$c}\nprofile.e={match={},$c,\
        env={keep=['KEPT','LD_X','PATH'],set={SET='two'}}}\" >restricted.toml";
    const KEEP: &str = "KEPT=one HIDDEN=no LD_X=no rpsh -c ./printenv KEPT HIDDEN LD_X PATH SET; \
        echo $KEPT-${HIDDEN-unset}-${LD_X-unset}-${HOME-unset}-$SET";
    const NO: &str = "tool is not allowed";
    const PIPE: &str = "s=1\npsh: restricted: a pipeline is not allowed";
    let rows: &[Row] = &[
        (TOOL, "rpsh -c tool", 0, "ran\n"),
        (TOOL, "rpsh -c tool --server", 0, "ran --server\n"),
        (TOOL, "rpsh -c tool --server -logD . /srv", 0, "ran --server -logD . /srv"),
        (TOOL, "rpsh -c tool -v abc", 0, "ran -v abc"),
        // Each is refused, also the last: the program gets that argument up to the NUL.
        (
            TOOL,
            "rpsh -c tool -e sh || tool x --server || tool -v || tool -v abbc || tool -v abc d || \
             tool '' || tool -v $'a\\0c' || echo none",
            0,
            "none",
        ),
        (TOOL, "rpsh -c shopt -s extglob; tool x", 1, NO),
        (TOOL, "rpsh -c other; echo s=$?", 0, "s=1\npsh: restricted: other is not allowed"),
        (TOOL, "rpsh -c none", 1, "none is not allowed"),
        (TOOL, "rpsh -c ./tool; bin/tool", 0, "ran\nran\n"),
        (TOOL, "rpsh -c bin/link", 1, "bin/link is not allowed"),
        (TOOL, "rpsh -c command tool; unguarded tool", 0, "ran\nran\n"),
        (TOOL, "rpsh -c command other", 1, "other is not allowed"),
        (TOOL, "rpsh -c command -p tool", 1, NO),
        (TOOL, "rpsh -c unguarded other", 1, "other is not allowed"),
        (TOOL, "rpsh -c other | tool; echo s=$?", 0, PIPE),
        (TOOL, "rpsh-q -c tool | tool", 0, "ran\n"),
        (TOOL, "rpsh-q -c tool | other", 1, "other is not allowed"),
        (ENV, KEEP, 0, "one\ntwo\none-unset-unset-unset-two"),
        (ENV, "KEPT=one rpsh --clean-env -c ./printenv KEPT", 0, "one\n"),
        // A plain assignment changes the variable of the shell only.
        (ENV, "KEPT=1 rpsh -c KEPT=2 SET=3; ./printenv KEPT SET; echo $KEPT$SET", 0, "1\ntwo\n23"),
        (ENV, "KEPT=one rpsh-none -c ./printenv KEPT; echo $?-${KEPT-unset}", 0, "1-unset"),
    ];
    rows.iter().copied().for_each(check);
}

/// True when `/bin/sh` is a link of root. A build sandbox has none, and in the namespace of the mutants root
/// is no one.
#[cfg(feature = "test-hooks")]
fn has_root_link() -> bool {
    std::fs::symlink_metadata("/bin/sh")
        .is_ok_and(|link| link.is_symlink() && std::os::unix::fs::MetadataExt::uid(&link) == 0)
}

/// A link of root in a listed path is followed also in a user namespace, where the files of root have the
/// owner of no one. A link of the user is refused there too.
#[cfg(feature = "test-hooks")]
#[test]
fn links_of_root_in_a_namespace() {
    for list in ["read", "write", "exec"] {
        let root = format!("profile.p={{match={{}},paths.{list}=['/bin/sh']}}");
        if has_root_link() {
            check_with((&root, "CWD=/ rpsh -c echo ran", 0, "ran"), None);
        }
        let files = format!(
            "$ mkdir d; ln -s d l; echo \"profile.p={{match={{}},paths.{list}=['$PWD/l'],layers.tmp='shared'}}\" \
             >restricted.toml"
        );
        check_with((&files, "rpsh -c :", 1, "/l: a symbolic link"), None);
    }
}

/// The kernel limits the shell and its programs to the files of the profile.
#[cfg(feature = "test-hooks")]
#[test]
fn landlock() {
    const NO: &str = "Permission denied";
    let rows: &[Row] = &[
        (LAYER, "rpsh -c cat in/data", 0, "data"),
        (LAYER, "rpsh -c cat deny", 1, NO),
        // A listed file gets the rights of a file only.
        (LAYER, "rpsh -c cat f", 0, "file"),
        // Only the regular file of a command gets a rule.
        (LAYER, "rpsh -c cat /dev/null", 1, NO),
        (LAYER, "rpsh -c cat in/link", 1, NO),
        (LAYER, "rpsh -c touch marker", 1, NO),
        (LAYER, "rpsh -c touch out/x; cat out/x && echo wrote", 0, "wrote"),
        (LAYER, "rpsh -c ./tool", 0, "ran"),
        // The shell reads its script under the layer too.
        (LAYER, "rpsh s", 126, NO),
        (LAYER, "rpsh-best -c cat deny", 1, NO),
        (LAYER, "rpsh-off -c cat deny", 0, "hidden"),
    ];
    rows.iter().copied().for_each(check);
}

/// Only a program of `commands` or `paths.exec` runs: the right to read or write a file does not give the
/// right to execute it, whoever starts it.
#[cfg(feature = "test-hooks")]
#[test]
fn execute() {
    const NO: &str = "Permission denied";
    let mut starts = vec![
        ("env @/tool -c 'echo ran'", 126, NO),
        ("env @/link -c 'echo ran'", 126, NO),
        ("sh -c '@/tool -c \"echo ran\"'", 126, NO),
        ("sh -c 'PATH=@; tool -c \"echo ran\"'", 126, NO),
    ];
    if Command::new("git").arg("--version").output().is_ok() {
        starts.push(("git --exec-path=@ x -c 'echo ran'", 128, "git-x"));
    }
    for (start, status, want) in starts {
        for folder in ["in", "in/w", "out"] {
            let line = format!("rpsh -c {}", start.replace('@', folder));
            check_with((EXEC, &line, status, want), None);
        }
        let line = format!("rpsh-x -c {}", start.replace('@', "outx"));
        check_with((EXEC, &line, 0, "ran\n"), None);
    }
    let rows: &[Row] = &[
        // The allowlist of the shell is a check of its own.
        (EXEC, "rpsh-x -c outx/tool -c 'echo ran'", 1, "outx/tool is not allowed"),
        (EXEC, "rpsh-x -c env out/tool", 126, NO),
        (EXEC, "rpsh-f -c env in/three", 0, "ran\n"),
        (EXEC, "rpsh-f -c env in/w/tool", 126, NO),
        (EXEC, "rpsh -c ./two", 0, "ran\n"),
        (EXEC, "rpsh -c ./rel", 126, "./rel: Permission denied: paths.exec "),
        (EXEC, "rpsh -c ./plain", 126, "./plain: Permission denied\n"),
        (EXEC, "rpsh -c ./dull", 126, "./dull: Permission denied\n"),
    ];
    rows.iter().copied().for_each(check);
    let overlaps = [("w", "w"), ("w/x", "w"), ("w", "w/x"), ("w/../x", "x/none")];
    for (exec, write) in overlaps {
        for level in ["required", "best-effort", "off"] {
            let files = format!(
                "$ mkdir -p w/x x; echo \"profile.p={{match={{}},paths={{exec=['$PWD/{exec}'],\
                 write=['/none','$PWD/{write}']}},layers={{landlock='{level}',$OPEN}}}}\" >restricted.toml"
            );
            let want = format!("/{exec} of paths.exec overlaps ");
            check_with((&files, "rpsh -c :", 1, &want), None);
            check_with((&files, "rpsh -c :", 1, &format!("/{write} of paths.write")), None);
        }
    }
}

/// No file that gets the right to execute is one that the user can write or choose: a program of `commands`,
/// or what the kernel starts with it or with a file of `paths.exec`. `r` is only read, `w` is written.
#[cfg(feature = "test-hooks")]
#[test]
fn a_program_is_not_in_a_written_folder() {
    // The files, with `out` a link in `w` to a program that is not in it. Then a program, an entry of
    // `paths.exec`, one of `paths.write`, and what is refused.
    let files = "$ mkdir -p r w/sub; printf '#!%s\\necho ran\\n' \"$(command -v sh)\" >r/tool; cp r/tool w; \
        echo \"#!$PWD/w/tool\" >r/script; echo \"#!$PWD/w/out\" >r/by; echo \"#!$PWD/r/tool/\" >r/slash; chmod 755 r/* w/*; ln -s ../w/tool r/link; \
        ln -s ../w/later r/later; ln -s ../r/tool w/out; ln -s ../../r/tool w/sub/out; ln -s ../w/out r/chain; ";
    let rows = [
        ("w/tool", "", "w", "w/tool of commands"),
        ("w/tool", "", "w/tool", "w/tool of commands"),
        ("w/none", "", "w", "w/none of commands"),
        ("w/none", "", "w/none", "w/none of commands"),
        ("w/none/x", "", "w/none", "w/none/x of commands"),
        ("w/tool/x", "", "w", "w/tool/x of commands"),
        ("r/link", "", "w", "r/link of commands"),
        ("r/later", "", "w", "r/later of commands"),
        ("r/script", "", "w", "w/tool of commands"),
        ("w/out", "", "w", "w/out of commands"),
        ("w/sub/out", "", "w", "w/sub/out of commands"),
        ("w/sub/../../r/tool", "", "w", "w/sub/../../r/tool of commands"),
        ("r/chain", "", "w", "r/chain of commands"),
        ("r/by", "", "w", "w/out of commands"),
        ("r/tool", "r/script", "w", "w/tool of paths.exec"),
        ("r/tool", "r/by", "w", "w/out of paths.exec"),
        // A way to the written folder through the one of the programs gives no right in it.
        ("r/tool", "r", "r/../w", ""),
        ("r/tool", "r", "none", ""),
        // The slash makes the interpreter a missing one, which stops no other program.
        ("r/tool", "r/slash", "none", ""),
    ];
    for (program, exec, write, refused) in rows {
        let exec = if exec.is_empty() { String::new() } else { format!("exec=['$PWD/{exec}'],") };
        for level in ["required", "best-effort", "off"] {
            let files = format!(
                "{files}echo \"profile.p={{match={{}},commands=[{{path='$PWD/{program}'}},{{path='$PWD'}}],\
                 paths={{{exec}read=[$LIBS,'$PWD/r'],write=['$PWD/{write}']}},\
                 layers={{landlock='{level}',$OPEN}}}}\" >restricted.toml"
            );
            if refused.is_empty() {
                check_with((&files, "rpsh -c r/tool", 0, "ran\n"), None);
                continue;
            }
            let line = format!("rpsh -c {program}");
            check_with((&files, &line, 1, &format!("/{refused} overlaps ")), None);
            check_with((&files, &line, 1, &format!("/{write} of paths.write")), None);
        }
    }
    // A new target for the link, in the session that would run it.
    let relink = format!(
        "{files}echo \"profile.p={{match={{}},commands=[{{path='$PWD/w/out',args=['*']}},{{path='$(command -v ln)',args=['*']}}],\
         env.set.PATH='$PATH',paths.write=['$PWD/w'],layers={{landlock='off',$OPEN}}}}\" >restricted.toml"
    );
    let line = "rpsh -c ln -sfn \"$PWD/r/script\" w/out; w/out";
    check_with((&relink, line, 1, "w/out of commands overlaps"), None);
    let all = relink.replace("write=['$PWD/w']", "write=['/']");
    check_with((&all, line, 1, " of commands overlaps / of paths.write"), None);
}

/// Few descriptors do not turn the check off, and take no program away. A script that is its own
/// interpreter does not hang the start.
#[cfg(feature = "test-hooks")]
#[test]
fn a_low_limit_of_descriptors() {
    const MANY: &str = "$ mkdir r w; for n in $(seq 40); do printf '#!%s\\necho ran\\n' \"$(command -v sh)\" >r/$n; \
        done; cp r/1 w; echo \"#!$PWD/r/self\" >r/self; chmod 755 r/* w/*; good=$(for n in self $(seq 40); do printf \"{path='$PWD/r/$n'},\"; done); \
        for level in off required; do p=\"paths={read=[$LIBS,'$PWD/r'],write=['$PWD/w']}\"; \
        l=\"layers={landlock='$level',$OPEN}\"; echo \"profile.good-$level={commands=[$good],$p,$l}\"; \
        echo \"profile.bad-$level={commands=[$good{path='$PWD/w/1'}],$p,$l}\"; done >restricted.toml; \
        echo \"profile.read={paths.read=[$(for n in $(seq 40); do printf \"'/bin/sh',\"; done)]}\" >>restricted.toml";
    let dir = folder(MANY);
    for (profile, status, want) in [
        ("good-off", 0, "ran\n"),
        ("good-required", 0, "ran\n"),
        ("bad-off", 1, "/w/1 of commands overlaps "),
        ("bad-required", 1, "/w/1 of commands overlaps "),
        // The first error counts, not the one of a second walk in the namespace.
        ("read", 1, if has_root_link() { "/bin/sh: Too many open files" } else { "/bin/sh: " }),
    ] {
        let mut sh = Command::new("sh");
        let start = "ulimit -n 20; cd /; exec timeout -s KILL 60 \"$0\" --profile \"$1\" -c \"$2\"";
        sh.args(["-c", start, PSH, profile, &format!("{}/r/40", dir.0.display())]);
        let out = common::run_with(sh.env("PSH_TEST_POLICY_ROOT", &dir.0));
        let text = stdout(&out) + &stderr(&out);
        assert!(out.status.code() == Some(status) && text.contains(want), "{profile}: {text}");
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn namespaces_and_seccomp() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listen on the loopback");
    let port = listener.local_addr().expect("the address").port();
    // In the real `/tmp`, also when `TMPDIR` names another folder.
    let real = TempDir(layers_dir().into());
    std::fs::create_dir_all(&real.0).expect("a folder in /tmp");
    real.file("seen", b"outside", 0o644);
    let (dir, made) = (real.0.display(), real.0.with_extension("made"));
    // The socket of another shell: `--ctl` finds it by `XDG_RUNTIME_DIR`. `unix` has the layers
    // of `all`, but the shared `/tmp` that holds the socket.
    // A killed run leaves its socket behind, and each jail numbers its processes the same way.
    std::fs::create_dir_all(real.0.join("pumice")).expect("the folder of the sockets");
    drop(std::fs::remove_file(real.0.join("pumice/1.sock")));
    let ipc = std::os::unix::net::UnixListener::bind(real.0.join("pumice/1.sock")).expect("bind");
    drop(std::thread::spawn(move || {
        for stream in ipc.incoming().flatten() {
            let mut line = String::new();
            let mut stream = std::io::BufReader::new(stream);
            // The probe of `--ctl` sends nothing.
            if std::io::BufRead::read_line(&mut stream, &mut line).is_ok_and(|n| n > 0) {
                drop(std::io::Write::write_all(stream.get_mut(), b"{\"id\":1,\"ok\":true}\n"));
            }
        }
    }));
    let ctl = format!("{PSH} --ctl --pid 1 query");
    let signal = format!("bash -c 'kill -0 {}'", std::process::id());
    let connect = format!("bash -c ':</dev/tcp/127.0.0.1/{port}' && echo open");
    let second = format!("{PSH} --profile net -c : && echo ran");
    let write = format!("touch {0} && cat - {0} <<E && echo ran\nhere\nE", made.display());
    let rows = [
        (format!("rpsh-open -c {connect}"), 0, "open"),
        (format!("rpsh-net -c {connect}"), 1, "Network is unreachable"),
        (format!("rpsh-open -c cat {dir}/seen"), 0, "outside"),
        (format!("CWD=/ rpsh-tmp -c cat {dir}/seen"), 1, "No such file"),
        (format!("CWD=/ rpsh-all -c {write}"), 0, "here\nran"),
        (format!("CWD={dir} rpsh-tmp -c :"), 1, "the current folder is not in the private /tmp"),
        // A second restricted shell calls `unshare`.
        (format!("rpsh-open -c {second}"), 0, "ran"),
        (format!("rpsh-filter -c {second}"), 1, "net are not available: Operation not permitted"),
        (format!("rpsh-open -c {ctl}"), 0, "\"ok\":true"),
        (format!("rpsh-unix -c {ctl}"), 1, "\"ok\":false"),
    ];
    for (line, status, want) in &rows {
        check_with((LAYERS, line, *status, want), None);
    }
    // Below Linux 6.12 (ABI 6) the kernel has no signal scope, and the row would fail for no bug.
    let scope =
        Ruleset::default().set_compatibility(CompatLevel::HardRequirement).scope(Scope::Signal);
    if scope.and_then(Ruleset::create).is_ok() {
        check_with(
            (LAYERS, &format!("CWD=/ rpsh-all -c {signal}"), 1, "Operation not permitted"),
            None,
        );
    } else {
        eprintln!("skipped: the kernel has no Landlock signal scope");
    }
    assert!(!made.exists(), "a file of the private /tmp is in the real one");
}

#[cfg(feature = "test-hooks")]
#[test]
fn ssh_original_command() {
    let run = |line, status, want, text| check_with((TOOL, line, status, want), Some(text));
    run("rpsh", 0, "ran\n", "tool");
    run("rpsh -s", 0, "ran --server a b c d e f", "tool --server 'a b' \"c d\" e\\ f");
    run("TTY=1 rpsh", 0, "$x * ~ {a,b} if\n", "echo '$x' \"*\" \\~ '{a,b}' if");
    run("rpsh", 1, "other is not allowed", "other");
    run("rpsh -c echo given", 0, "given", "other");
    let refused: [&[&str]; 5] = [
        &["", "x $HOME", "x \"$HOME\"", "x $'a'", "x a$", "x `x`", "x $(x)", "x ~", "x *"],
        &["x a?", "x [a]", "x {a,b}", "a=1 x", "export a=b", "x >f", "x; x", "x & x", "x | x"],
        &["x && x", "x\nx", "x\n", "! x", "{ x; }", "(x)", "if x; then x; fi"],
        &["x # no", "x \\\nno", "x 'a\nb'", "x \"a\nb\""],
        &["x '"],
    ];
    for text in refused.concat() {
        run("rpsh", 1, "SSH_ORIGINAL_COMMAND is not one command of plain words", text);
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn syslog() {
    let long = format!("echo {}", "a".repeat(2000));
    let cut = format!("yes argv=echo {}", "a".repeat(1019));
    let user = stdout(&common::run_with(Command::new("id").arg("-un")));
    let head = format!("<86>psh: profile=p user={} allowed=", user.trim());
    let rows: &[(&str, &[&str])] = &[
        ("tool; other", &["yes argv=tool", "no argv=other"]),
        ("command other", &["yes argv=command other", "no argv=other"]),
        ("eval x", &["no argv=eval x"]),
        ("tool >marker", &["no argv=tool"]),
        ("PATH=x tool", &["no argv=tool"]),
        (
            "set -o guard; rm --no-preserve-root x",
            &["yes argv=set -o guard", "no argv=rm --no-preserve-root x"],
        ),
        ("declare -a a=(one) b+=(2) c", &["yes argv=declare -a a=(one) b+=(2) c"]),
        ("export PATH=(x)", &["yes argv=export PATH=(x)"]),
        ("PATH=x declare a=($y)", &["no argv=declare a=($y)"]),
        ("other | tool", &["no argv=other | tool"]),
        // A refused `cd` has one `no` line and no `yes` line.
        ("cd -P bin", &["no argv=cd -P bin"]),
        ("cd nowhere", &["yes argv=cd nowhere"]),
        ("pushd bin", &["no argv=pushd bin"]),
        ("cd ''", &["yes argv=cd "]),
        ("cd -Z", &["yes argv=cd -Z"]),
        ("cd +999", &["yes argv=cd +999"]),
        ("echo $'a\\n\\001'", &["yes argv=echo a\\n\\x01"]),
        (&long, &[&cut]),
        // The text of `SSH_ORIGINAL_COMMAND`.
        ("", &["no argv=echo $HOME"]),
    ];
    for &(script, lines) in rows {
        let dir = folder(TOOL);
        let socket = UnixDatagram::bind(dir.0.join("log")).expect("bind the log socket");
        socket.set_nonblocking(true).expect("nonblocking socket");
        let mut command = Command::new(PSH);
        command.arg0("rpsh").current_dir(&dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
        command.env("SSH_ORIGINAL_COMMAND", "echo $HOME");
        command.args(["-c", script].iter().take_while(|_| !script.is_empty()));
        common::run_with(&mut command);
        let mut buffer = [0; 4096];
        let next = || socket.recv(&mut buffer).ok().map(|n| buffer[..n].escape_ascii().to_string());
        let sent: Vec<_> = std::iter::from_fn(next).collect();
        let want = lines.iter().map(|l| format!("{head}{l}").as_bytes().escape_ascii().to_string());
        let want: Vec<_> = want.collect();
        assert_eq!(sent, want, "{script:?}");
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn interactive_shell_reads_and_writes_no_user_file() {
    let dir = folder(
        "$ >commzz; mkdir -p config/pumice; for f in etc-profile .profile env \
                      config/pumice/config.lua; do echo 'echo rc-was-read' >$f; done",
    );
    let root = dir.0.to_str().expect("UTF-8 path");
    let mut pty = common::Pty::start_as(&dir, "-rpsh", &[("PSH_TEST_POLICY_ROOT", root)]);
    pty.send("echo $((40 + 2))\r");
    assert!(!pty.expect("42").contains("rc-was-read"), "a startup file ran");
    // The spec of `git` is Lua, which has `commit`: only the file completes.
    pty.send("git comm\t");
    pty.expect("git commzz");
    pty.send("\x15PS1='$(touch marker)% '\r");
    pty.expect("command substitution is not allowed");
    pty.send("PS1='% '; complete -C 'touch marker' x\rx \t");
    pty.expect("a command string is not allowed");
    // The refusal of the completion does not change the status of the next command.
    pty.send("\x15true; echo s=$?\r");
    pty.expect("s=0");
    pty.send("$'./e\\e]0;P\\az'\r");
    pty.expect("./e\\u{1b}]0;P\\u{7}z");
    pty.send("set -o vi\recho\x1bv");
    pty.expect("an edit of the line is not allowed");
    pty.send("\x15:\r");
    assert_eq!(pty.finish(), 0, "status");
    assert!(!dir.0.join("marker").exists(), "a refused construct ran");
    assert!(!dir.0.join("data").exists(), "a history file");
}

/// The hooks of bash and zsh run nothing in a profile, whatever the environment, the policy or the user sets.
#[cfg(feature = "test-hooks")]
#[test]
fn no_shell_hook_runs() {
    let env = "interactive=true,env={keep=['precmd_functions','chpwd_functions'],set={PROMPT_COMMAND='echo BAD',";
    let dir = folder(&PATHS.replace("env={set={", env));
    let envs = [
        ("PSH_TEST_POLICY_ROOT", dir.0.to_str().expect("UTF-8 path")),
        ("precmd_functions", "echo"),
        ("chpwd_functions", "echo"),
        ("BASH_FUNC_precmd%%", "() { echo BAD; }"),
    ];
    let mut pty = common::Pty::start_as(&dir, "rpsh", &envs);
    let mut seen = String::new();
    for (keys, want) in [
        ("PROMPT_COMMAND='touch marker'\r", "a change of PROMPT_COMMAND is not allowed"),
        ("PROMPT_COMMAND+=(touch)\r", "a change of PROMPT_COMMAND is not allowed"),
        ("precmd() { touch marker; }\r", "a function definition is not allowed"),
        ("precmd_functions=(eval echo) preexec_functions=(echo) chpwd_functions=(echo)\r", "$ "),
        ("cd in; echo n$((1+1))\r", "\nn2\r\n"),
        (":\r", "$ "),
    ] {
        pty.send(keys);
        seen += &pty.expect(want);
    }
    assert_eq!(pty.finish(), 0, "status");
    assert!(!seen.contains("BAD") && !dir.0.join("marker").exists(), "a hook ran: {seen}");
}

/// A build without the feature `test-hooks` has no test root: it reads only `/etc/pumice`.
#[cfg(not(feature = "test-hooks"))]
#[test]
fn build_without_hooks_ignores_the_test_root() {
    let line = "psh --profile t -c echo ran";
    check(("profile.t={}", line, 1, "/etc/pumice: no policy file"));
}

// The log socket is a descriptor of the shell: `>&N` of its number is refused like the saved copies.
#[cfg(feature = "test-hooks")]
#[test]
fn the_log_descriptor_is_not_handed_to_a_program() {
    use std::fmt::Write as _;
    let dir = folder(TOOL);
    let _log = UnixDatagram::bind(dir.0.join("log")).expect("bind the log socket");
    let mut script = String::new();
    for n in 3..32 {
        write!(script, "echo x >&{n}; ").expect("a string");
    }
    let mut command = Command::new(PSH);
    command.arg0("rpsh").current_dir(&dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
    let text = stderr(&common::run_with(command.args(["-c", &script])));
    assert!(text.contains("bad fd number"), "{text}");
}

/// A program that uses the descriptors 3, a file, and 200, a socket; and the programs that show an
/// environment. No layer is on, so nothing but the start of the shell keeps a descriptor out. The
/// scripts are for `bash`: `sh` can be dash, which knows descriptors of one digit only.
#[cfg(feature = "test-hooks")]
const INHERIT: &str = "$ echo secret >file; echo ./tool >s; printf '#!%s\\nread x <&3 && echo \"read $x\"\\n\
    echo leak >&3\\necho leak >&200\\necho done\\n' \"$(command -v bash)\" >tool; chmod 755 tool; \
    mkdir home bin; printf '#!%s\\necho leak >&3\\necho leak >&200\\n' \"$(command -v bash)\" >bin/manpath; chmod 755 bin/manpath; \
    echo 'cat <&19' >new; chmod 755 new; \
    echo \"profile.p={match={},interactive=true,pipes=true,layers={landlock='off',$OPEN},paths={read=['$PWD'],write=['$PWD/home']},\
    env={keep=['KEPT'],set={PATH='$PATH',SET='two'}},commands=[{path='$PWD/tool'},{path='$PWD/new'},{path='$(command -v env)'},\
    {path='$(command -v cat)',args=['*']}]}\" >restricted.toml";

/// Starts `psh` in `dir` by the `bash` words `start`, with the descriptors of `INHERIT` and `input`.
/// Gives the output and what the socket got.
#[cfg(feature = "test-hooks")]
fn run_inheriting(dir: &TempDir, start: &str, input: &[u8]) -> (std::process::Output, String) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listen on the loopback");
    let port = listener.local_addr().expect("the address").port();
    let script = format!("exec 3<>file 200<>/dev/tcp/127.0.0.1/{port}; exec {start}");
    let mut command = Command::new("bash");
    command
        .args(["-c", &script])
        .current_dir(&dir.0)
        .env("PSH", PSH)
        .env("PSH_TEST_POLICY_ROOT", &dir.0);
    let path = format!("{}/bin:{}", dir.0.display(), std::env::var("PATH").expect("PATH"));
    command.env("HOME", dir.0.join("home")).env("PATH", path).env_remove("XDG_CONFIG_HOME");
    command.env_remove("SSH_ORIGINAL_COMMAND").env_remove("XDG_DATA_HOME").env_remove("MANPATH");
    let out = common::run_stdin(&mut command, input);
    let (mut socket, _) = listener.accept().expect("the connection of bash");
    let mut got = String::new();
    std::io::Read::read_to_string(&mut socket, &mut got).expect("read the socket");
    (out, got)
}

/// A restricted shell and its programs have the standard streams of the launcher and no other
/// descriptor; another shell passes each one on.
#[cfg(feature = "test-hooks")]
#[test]
fn inherited_descriptors() {
    let rows = [
        ("-a rpsh $PSH -c ./tool", "", false),
        ("-a rpsh $PSH s", "", false),
        ("-a rpsh $PSH", "./tool\n", false),
        ("-a -rpsh $PSH", "./tool\n", false),
        ("-a rpsh $PSH -i", "./tool\n", false),
        ("env SSH_ORIGINAL_COMMAND=./tool $PSH --profile p", "", false),
        ("$PSH -c ./tool", "", true),
    ];
    for (start, input, passes) in rows {
        let dir = folder(INHERIT);
        let (out, socket) = run_inheriting(&dir, start, input.as_bytes());
        let text = stdout(&out);
        assert!(text.contains("done\n"), "{start}: {text}{}", stderr(&out));
        assert_eq!(text.contains("read secret"), passes, "read of the file: {start}: {text}");
        let file = std::fs::read_to_string(dir.0.join("file")).expect("read the file");
        assert_eq!(file.contains("leak"), passes, "write to the file: {start}: {file}");
        assert_eq!(socket, if passes { "leak\n" } else { "" }, "the socket: {start}");
    }
    // The command line can not name one either.
    for (start, status, want) in [
        ("-a rpsh $PSH /dev/fd/3", 127, "/dev/fd/3: No such file"),
        ("-a rpsh $PSH <(echo ./tool)", 127, "No such file"),
        ("-a rpsh $PSH --trace-fd 3 -c :", 2, "--trace-fd: 3: not a descriptor"),
    ] {
        let (out, _) = run_inheriting(&folder(INHERIT), start, b"");
        assert_eq!(out.status.code(), Some(status), "{start}: {}", stderr(&out));
        assert!(stderr(&out).contains(want), "{start}: {}", stderr(&out));
    }
}

/// A stand-in for a module of the user database that keeps its connection open, one with and one without
/// close-on-exec. `enter` looks the user up, and so does `~root` in a script, after `confine`.
#[cfg(feature = "test-hooks")]
const LOOKUP: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <pwd.h>
#define KEEP(name, type) \
    int name(type key, struct passwd *pwd, char *buf, size_t len, struct passwd **out) { \
        open("file", O_RDWR | O_APPEND); \
        open("file", O_RDWR | O_APPEND | O_CLOEXEC); \
        int (*next)(type, struct passwd *, char *, size_t, struct passwd **) = dlsym(RTLD_NEXT, #name); \
        return next(key, pwd, buf, len, out); \
    }
KEEP(getpwuid_r, uid_t)
KEEP(getpwnam_r, const char *)
"#;

/// A script names only the standard streams and the descriptors that its redirections opened.
#[cfg(feature = "test-hooks")]
#[test]
fn a_script_names_its_own_descriptors_only() {
    const BAD: &str = "bad fd number";
    let build = TempDir::new();
    let source = build.file("lookup.c", LOOKUP.as_bytes(), 0o644);
    let library = build.0.join("lookup.so");
    let mut cc = Command::new("cc");
    let made = common::run_with(cc.args(["-shared", "-fPIC", "-o"]).arg(&library).arg(source));
    assert!(made.status.success(), "{}", stderr(&made));
    let run = |args: &[&str]| {
        let dir = folder(INHERIT);
        let mut command = Command::new(PSH);
        command.arg0("rpsh").args(args).current_dir(&dir.0).env("LD_PRELOAD", &library);
        let out = common::run_with(command.env("PSH_TEST_POLICY_ROOT", &dir.0));
        let file = std::fs::read_to_string(dir.0.join("file")).expect("read the file");
        assert_eq!(file, "secret\n", "{args:?}");
        (stdout(&out), stderr(&out), out.status.code())
    };
    let numbers: Vec<_> = (3..24).chain(100..104).map(|n: u8| n.to_string()).collect();
    let numbers = numbers.join(" ");
    // The program `tool` uses the descriptor 3 that it inherits.
    let uses =
        ["cat <&$n", "{ cat <&9; } 9<&$n", "echo leak >&$n", "./tool", "mapfile -u $n a; echo $a"];
    for each in uses {
        let (text, ..) = run(&["-c", &format!(": ~root; for n in {numbers}; do {each}; done")]);
        assert_eq!(text.replace(['\n'], "").replace("done", ""), "", "{each}");
    }
    assert_eq!(run(&["--trace-fd", "3", "-c", ":"]).2, Some(2), "a trace");
    let rows = [
        (": 3<s", "", BAD),
        (": 3<&-", "", BAD),
        ("{ :; } 19<s; cat <&19", "", BAD),
        ("{ { cat <&19; } 19<&-; cat <&19; } 19<s", "./tool\n", BAD),
        ("{ : ~root; cat <&19; } 19<s", "./tool\n", ""),
        ("{ { cat <&18; } 18<&19; } 19<s", "./tool\n", ""),
        ("{ echo a >&19; } 19>home/x; cat home/x", "a\n", ""),
        ("cat 19<<E <&19\nhere\nE", "here\n", ""),
        ("cat /proc/self/fd/99 99<s", "./tool\n", ""),
        ("{ echo a >&19 | cat; echo b | cat >&19; } 19>&1", "a\nb\n", ""),
        ("{ mapfile -u 19 a; echo $a; } 19<s", "./tool\n", ""),
        ("{ echo out; echo err >&2; } >home/x 2>&1; cat home/x", "out\nerr\n", ""),
        // A file that is not a program runs in a new shell.
        ("./new 19<s", "./tool\n", ""),
    ];
    for (script, want, error) in rows {
        let (text, errors, _) = run(&["-c", script]);
        assert_eq!(text, want, "{script}: {errors}");
        assert!(
            errors.contains(error) && errors.is_empty() == error.is_empty(),
            "{script}: {errors}"
        );
    }
}

/// The log lines that wait in `log`.
#[cfg(feature = "test-hooks")]
fn received(log: &UnixDatagram) -> Vec<String> {
    log.set_nonblocking(true).expect("nonblocking socket");
    let mut buffer = [0; 4096];
    let mut lines = Vec::new();
    while let Ok(size) = log.recv(&mut buffer) {
        lines.push(buffer[..size].escape_ascii().to_string());
    }
    lines
}

/// The descriptors of the shell itself have numbers from 100, so that a script can use the ones below.
#[cfg(feature = "test-hooks")]
#[test]
fn the_shell_keeps_low_numbers_free() {
    let run = |args: &[&str]| {
        let dir = folder(INHERIT);
        let log = UnixDatagram::bind(dir.0.join("log")).expect("bind the log socket");
        let mut command = Command::new(PSH);
        command.arg0("rpsh").args(args).current_dir(&dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
        let out = common::run_with(&mut command);
        (out.status.code(), stdout(&out), stderr(&out), received(&log))
    };
    for n in (3..=20).chain([99]) {
        let (_, text, errors, log) = run(&["-c", &format!("{{ cat <&{n}; }} {n}<s")]);
        assert_eq!((text.as_str(), errors.as_str(), log.len()), ("./tool\n", "", 1), "{n}");
    }
    // The log socket, the trace and the pipe of the time limit are neighbors. No line gets in another.
    let leaks = "for n in 100 101 102 103 104; do echo leak >&$n; done; ./tool";
    let (status, text, errors, log) = run(&["--timeout", "10", "--trace-fd", "2", "-c", leaks]);
    assert_eq!((status, text.as_str()), (Some(0), "done\n"), "{errors}");
    assert!(errors.lines().all(|l| l != "leak") && errors.contains("\"./tool\""), "{errors}");
    let ours = |line: &String| line.starts_with("<86>psh: profile=p ");
    assert!(log.iter().all(ours) && log.last().is_some_and(|l| l.ends_with("=./tool")), "{log:?}");
    let trace = run(&["--trace-fd", "100", "-c", ":"]);
    assert_eq!((trace.0, trace.2.contains("100: not a descriptor")), (Some(2), true), "{trace:?}");
}

/// The same at a prompt, where the shell also has a pipe for its signals and the terminal. Job control,
/// a resize and the log still work.
#[cfg(feature = "test-hooks")]
#[test]
fn a_prompt_keeps_low_numbers_free() {
    for name in ["rpsh", "psh"] {
        let dir = folder(INHERIT);
        let log = UnixDatagram::bind(dir.0.join("log")).expect("bind the log socket");
        let root = dir.0.to_str().expect("UTF-8 path");
        let mut pty = common::Pty::start_as(&dir, name, &[("PSH_TEST_POLICY_ROOT", root)]);
        pty.send("PS1='% '\r");
        pty.expect("\n% ");
        let open = std::fs::read_dir(format!("/proc/{}/fd", pty.pid())).expect("the descriptors");
        let number = |entry: std::io::Result<std::fs::DirEntry>| {
            entry.ok()?.file_name().to_str()?.parse::<i32>().ok()
        };
        let low: Vec<_> = open.filter_map(number).filter(|fd| (3..100).contains(fd)).collect();
        assert_eq!(low, [0; 0], "{name}");
        for n in [3, 4, 5, 10] {
            pty.send(format!("{{ cat <&{n}; }} {n}<s\r"));
            pty.expect("\n./tool\r\n% ");
        }
        // The text of `s` shows that `cat` runs and has the terminal.
        pty.send("cat s -\r");
        pty.expect("\n./tool\r\n");
        pty.send("\x1a");
        pty.expect("Stopped");
        pty.expect("% ");
        pty.send("fg\r");
        pty.expect("cat s -\r\n");
        pty.send("on\r\x04");
        pty.expect("on\r\n");
        pty.expect("% ");
        pty.send("echo abc");
        pty.expect("abc");
        pty.resize(40);
        pty.expect("\r\x1b[J% echo abc");
        pty.send("\r");
        pty.expect("\nabc\r\n");
        assert_eq!(pty.finish(), 0, "{name}");
        let sent = received(&log);
        let last = sent.last().is_some_and(|line| line.ends_with("allowed=yes argv=echo abc"));
        assert_eq!((last, sent.is_empty()), (name == "rpsh", name == "psh"), "{sent:?}");
    }
}

/// The options that act without a script are decided after the mode, so they start no program and write
/// no file. `cli.rs` has them for a shell that is not restricted.
#[cfg(feature = "test-hooks")]
#[test]
fn options_that_act_are_refused() {
    for option in ["--update-completions", "--init-config"] {
        for name in ["rpsh", "rpsh-p", "-rpsh"] {
            let dir = folder(INHERIT);
            let (out, socket) = run_inheriting(&dir, &format!("-a {name} $PSH {option}"), b"");
            let file = std::fs::read_to_string(dir.0.join("file")).expect("read the file");
            assert_eq!((file.as_str(), socket.as_str()), ("secret\n", ""), "{name} {option}");
            let made = std::fs::read_dir(dir.0.join("home")).expect("the home folder").count();
            assert_eq!(made, 0, "files of {name} {option}");
            let want = format!("psh: restricted: {option} is not allowed\n");
            assert_eq!((out.status.code(), stderr(&out)), (Some(1), want), "{name} {option}");
        }
    }
}

/// A kernel, or a filter of the launcher, that has no `close_range`, or not its close-on-exec flag.
#[cfg(feature = "test-hooks")]
#[test]
fn descriptors_that_stay_open_refuse_the_start() {
    use seccompiler::{
        BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
        SeccompRule,
    };
    let flag = SeccompCondition::new(2, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, 4);
    let flag = SeccompRule::new(vec![flag.expect("a condition")]).expect("a rule");
    for (rules, error) in [(Vec::new(), nix::libc::ENOSYS), (vec![flag], nix::libc::EINVAL)] {
        let calls = [(nix::libc::SYS_close_range, rules)].into();
        let fail = SeccompAction::Errno(error.unsigned_abs());
        let arch = std::env::consts::ARCH.try_into().expect("a known architecture");
        let filter = SeccompFilter::new(calls, SeccompAction::Allow, fail, arch);
        let filter = BpfProgram::try_from(filter.expect("a filter")).expect("a program");
        let dir = folder(INHERIT);
        let mut command = Command::new(PSH);
        command.arg0("rpsh").args(["-c", "echo ran"]).env("PSH_TEST_POLICY_ROOT", &dir.0);
        #[expect(unsafe_code, reason = "the filter is for the child only")]
        // SAFETY: the filter is made before the fork; the child only makes the calls that apply it.
        unsafe {
            command.pre_exec(move || {
                seccompiler::apply_filter(&filter).map_err(|_| std::io::ErrorKind::Other.into())
            });
        }
        let out = common::run_with(&mut command);
        assert_eq!((out.status.code(), stdout(&out).as_str()), (Some(1), ""), "{}", stderr(&out));
        assert!(stderr(&out).contains("inherited descriptors stay open"), "{}", stderr(&out));
    }
}

/// Entries that `Command` can not send: a name that starts with `=`, and text with no `=`.
#[cfg(feature = "test-hooks")]
#[test]
fn inherited_environment() {
    let dir = folder(INHERIT);
    let c = |text: &str| std::ffi::CString::new(text).expect("no NUL");
    let root = format!("PSH_TEST_POLICY_ROOT={}", dir.0.display());
    let path = format!("PATH={}", std::env::var("PATH").expect("PATH"));
    let odd = ["KEPT=one", "HIDDEN=no", "=odd=no", "=no", "no", "", "KEPT", &root, &path].map(c);
    let run = |args: &[&str]| {
        let args: Vec<_> = std::iter::once(&"psh").chain(args).map(|arg| c(arg)).collect();
        let (file, odd) = (c(PSH), odd.clone());
        let mut command = Command::new(PSH);
        command.current_dir(&dir.0);
        #[expect(unsafe_code, reason = "only execve() sends such an environment")]
        // SAFETY: execve is async-signal-safe, and its arguments are made before the fork.
        unsafe {
            command
                .pre_exec(move || Err(nix::unistd::execve(&file, &args, &odd).unwrap_err().into()));
        }
        let out = common::run_with(&mut command);
        assert!(out.status.success(), "{}", stderr(&out));
        // The order of a shell that is not restricted is not fixed.
        let text = stdout(&out).replace('\0', "");
        let mut lines: Vec<_> = text.lines().map(str::to_owned).collect();
        lines.sort();
        lines
    };
    // The kernel shows the memory of the first environment in `/proc`, as NUL bytes when it is gone.
    let shown = "env; cat /proc/$$/environ";
    assert_eq!(run(&["--profile", "p", "-c", shown]), ["KEPT=one", &path, "SET=two"]);
    assert_eq!(run(&["--clean-env", "--env", "KEPT", "-c", shown]), ["KEPT=one", &path]);
    let got = run(&["-c", "env"]);
    let passes = |entry: &str| got.iter().any(|line| line == entry);
    assert!(passes("KEPT=one") && passes("HIDDEN=no"), "a plain shell: {got:?}");
}

/// No value that is dropped is left in the memory of the shell, also not in a block that is free.
#[cfg(feature = "test-hooks")]
#[test]
fn dropped_values_leave_the_memory() {
    use std::io::{BufRead as _, Write as _};
    use std::os::unix::fs::FileExt as _;
    // A free block loses its first bytes only, so the mark fills the value.
    let copies = |start: &str, args: &[&str]| {
        let dir = folder(INHERIT);
        let mut command = Command::new(PSH);
        command.arg0(start).args(args).args(["-c", "cat; :"]).env("KEPT", "keptkept");
        for name in ["SSH_CONNECTION", "SSH_ORIGINAL_COMMAND"] {
            command.env(name, "dropdrop".repeat(250));
        }
        for i in 0..4 {
            command.env(format!("HIDDEN{i}"), "dropdrop".repeat(5 << (3 * i)));
        }
        command.current_dir(&dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
        let pipe = std::process::Stdio::piped;
        let mut shell = command.stdin(pipe()).stdout(pipe()).spawn().expect("start psh");
        let mut input = shell.stdin.take().expect("the input");
        input.write_all(b"up\n").expect("write to cat");
        let mut up = String::new();
        let mut output = std::io::BufReader::new(shell.stdout.take().expect("the output"));
        output.read_line(&mut up).expect("read from cat");
        assert_eq!(up, "up\n", "{start} {args:?}");
        let open = |name| std::fs::File::open(format!("/proc/{}/{name}", shell.id()));
        let memory = open("mem").expect("open the memory");
        let maps = std::io::read_to_string(open("maps").expect("open the map")).expect("the map");
        let mut found = [0, 0];
        for line in maps.lines().filter(|l| l.contains(" rw") && !l.contains(".so")) {
            let range = line.split([' ', '-']).take(2);
            let range: Vec<_> = range.map(|n| u64::from_str_radix(n, 16).expect("hex")).collect();
            let mut bytes = vec![0; usize::try_from(range[1] - range[0]).expect("a size")];
            memory.read_exact_at(&mut bytes, range[0]).expect("read the memory");
            for (count, mark) in found.iter_mut().zip([b"keptkept", b"dropdrop"]) {
                *count += bytes.windows(mark.len()).filter(|part| part == mark).count();
            }
        }
        drop(input);
        assert!(shell.wait().expect("the end of psh").success());
        found.map(|count| count > 0)
    };
    assert_eq!(copies("rpsh", &[]), [true, false], "by the rules");
    assert_eq!(copies("psh", &["--profile", "p"]), [true, false], "by name");
    assert_eq!(copies("psh", &["--clean-env", "--env", "KEPT"]), [true, false], "--clean-env");
    assert_eq!(copies("psh", &[]), [true, true], "a plain shell");
}

/// The filter leaves the socket families of normal network programs. The test is also the program
/// that the restricted shell runs, which prints each socket that it can not make.
#[cfg(feature = "test-hooks")]
#[test]
fn socket_families() {
    use nix::libc;
    const ROWS: [(&str, i32, i32, i32); 7] = [
        ("unix", libc::AF_UNIX, libc::SOCK_STREAM, 0),
        ("inet", libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0),
        ("inet6", libc::AF_INET6, libc::SOCK_STREAM, libc::IPPROTO_TCP),
        ("route", libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_ROUTE),
        ("vsock", libc::AF_VSOCK, libc::SOCK_STREAM, 0),
        ("alg", libc::AF_ALG, libc::SOCK_SEQPACKET, 0),
        ("diag", libc::AF_NETLINK, libc::SOCK_RAW, libc::NETLINK_SOCK_DIAG),
    ];
    if std::env::var_os("SOCKETS").is_some() {
        for (name, family, kind, protocol) in ROWS {
            #[expect(unsafe_code, reason = "nix has no type for each family")]
            // SAFETY: socket() takes three numbers. The process ends soon and closes the descriptor.
            let made = unsafe { libc::socket(family, kind, protocol) };
            if made == -1 && nix::errno::Errno::last() == nix::errno::Errno::EPERM {
                println!("no {name}");
            }
        }
        return;
    }
    let me = std::env::current_exe().expect("the path of the test");
    let me = me.display();
    let policy = format!(
        "profile.p={{match={{}},env={{set={{SOCKETS='1'}}}},commands=[{{path='{me}',args=['*']}}],\
         layers={{landlock='off',net=true,tmp='shared'}}}}"
    );
    let dir = folder(&policy);
    let mut command = Command::new(PSH);
    command.arg0("rpsh").env("PSH_TEST_POLICY_ROOT", &dir.0);
    command.args(["-c", &format!("{me} --exact socket_families --nocapture")]);
    let out = common::run_with(&mut command);
    let text = stdout(&out);
    assert!(out.status.success(), "{text}{}", stderr(&out));
    let denied: Vec<_> = text.lines().filter_map(|line| line.strip_prefix("no ")).collect();
    assert_eq!(denied, ["vsock", "alg", "diag"], "{text}");
}
