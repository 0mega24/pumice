//! Restricted mode: the root-owned policy files, the profile of one invocation and the refusals.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{CStr, CString, OsStr, OsString};
use std::fmt::Display;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::iter::successors;
use std::os::fd::RawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt as _};
use std::os::unix::fs::{FileExt as _, MetadataExt, OpenOptionsExt};
use std::os::unix::net::UnixDatagram;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use landlock::{
    ABI, Access as _, AccessFs, BitFlags, LandlockStatus, PathBeneath, Ruleset, RulesetAttr as _,
    RulesetCreated, RulesetCreatedAttr as _, RulesetError, Scope, make_bitflags,
    path_beneath_rules,
};
use nix::errno::Errno;
use nix::fcntl::{AT_FDCWD, OFlag, openat, readlinkat};
use nix::libc;
use nix::sys::stat::Mode;
use psh_syntax::{Redirect, RedirectKind, RedirectOp, Span, TokenKind};
use seccompiler::{
    BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
    SeccompRule, apply_filter, sock_filter,
};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::Invocation;
use crate::builtin::Builtin;
use crate::bytes::lines_for;
use crate::field::{Field, Origin};
use crate::pattern::Pattern;
use crate::redir::high;
use crate::shell::{Exec, Options, Shell, json_error, position};
use crate::sys;

/// The profile of the shell. A global, so that a script that runs in a new shell has it too.
static PROFILE: OnceLock<Profile> = OnceLock::new();

/// What `deny` refused in the command that runs. A global, because `report` has no shell.
static DENIED: Mutex<Option<String>> = Mutex::new(None);

/// The descriptors that redirections of the script opened. A global, as `PROFILE`.
static OPENED: Mutex<Vec<RawFd>> = Mutex::new(Vec::new());

/// True when Landlock limits the shell, and not only when the profile asks for it.
static LANDLOCKED: AtomicBool = AtomicBool::new(false);

/// The variables that name a file or code that the shell, or a program that it starts, loads or
/// runs, and `IFS`. Also each name that starts with `LD_`.
const PROTECTED: [&[u8]; 13] = [
    b"PATH",
    b"ENV",
    b"SHELL",
    b"BASH_ENV",
    b"IFS",
    b"HOME",
    b"XDG_CONFIG_HOME",
    b"XDG_DATA_HOME",
    b"FPATH",
    b"PROMPT_COMMAND",
    b"FCEDIT",
    b"VISUAL",
    b"EDITOR",
];

/// The system calls that the `default` filter refuses, whatever their arguments.
const DENIED_CALLS: &[libc::c_long] = &[
    // Kernel code.
    libc::SYS_init_module,
    libc::SYS_finit_module,
    libc::SYS_delete_module,
    libc::SYS_kexec_load,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_kexec_file_load,
    // `kexec_file_load`: `libc` does not name it for each target.
    #[cfg(target_arch = "aarch64")]
    294,
    // The state of the machine.
    libc::SYS_reboot,
    libc::SYS_swapon,
    libc::SYS_swapoff,
    libc::SYS_acct,
    libc::SYS_quotactl,
    libc::SYS_quotactl_fd,
    libc::SYS_syslog,
    // The clock.
    libc::SYS_settimeofday,
    libc::SYS_clock_settime,
    libc::SYS_clock_adjtime,
    libc::SYS_adjtimex,
    // Mounts and roots.
    libc::SYS_mount,
    libc::SYS_umount2,
    libc::SYS_open_tree,
    // `open_tree_attr`.
    467,
    libc::SYS_move_mount,
    libc::SYS_fsopen,
    libc::SYS_fsconfig,
    libc::SYS_fsmount,
    libc::SYS_fspick,
    libc::SYS_mount_setattr,
    libc::SYS_pivot_root,
    libc::SYS_chroot,
    // Namespaces.
    libc::SYS_unshare,
    libc::SYS_setns,
    // Other processes.
    libc::SYS_ptrace,
    libc::SYS_process_vm_readv,
    libc::SYS_process_vm_writev,
    libc::SYS_pidfd_getfd,
    // Large kernel interfaces.
    libc::SYS_bpf,
    libc::SYS_perf_event_open,
    libc::SYS_userfaultfd,
    libc::SYS_io_uring_setup,
    libc::SYS_io_uring_enter,
    libc::SYS_io_uring_register,
    // Keys.
    libc::SYS_keyctl,
    libc::SYS_add_key,
    libc::SYS_request_key,
    // Files without a path.
    libc::SYS_open_by_handle_at,
    // The ports of the hardware.
    #[cfg(target_arch = "x86_64")]
    libc::SYS_iopl,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_ioperm,
];

/// The flags of `clone` that make a namespace.
const NAMESPACES: [libc::c_int; 7] = [
    libc::CLONE_NEWNS,
    libc::CLONE_NEWCGROUP,
    libc::CLONE_NEWUTS,
    libc::CLONE_NEWIPC,
    libc::CLONE_NEWUSER,
    libc::CLONE_NEWPID,
    libc::CLONE_NEWNET,
];

/// The `ioctl` requests that the `default` filter refuses: `TIOCSTI` and `TIOCLINUX` type into
/// a terminal, and `USERFAULTFD_IOC_NEW` on `/dev/userfaultfd` does what `userfaultfd` does.
const DENIED_REQUESTS: [u64; 3] = [0x5412, 0x541c, 0xaa00];

/// The old socket type of a packet socket, which `libc` does not name for each target.
const SOCK_PACKET: libc::c_int = 10;

/// The protocol that makes an SMC socket of an IP family (Linux 6.11).
const IPPROTO_SMC: u64 = 256;

/// A filter program that gives `ENOSYS` for each call number from `0x4000_0000`: the x32 calls,
/// which have the architecture of `x86_64` and other numbers than the table.
const NO_X32: [sock_filter; 4] = [
    // Load the number; jump over the return when it is lower.
    sock_filter { code: 0x20, jt: 0, jf: 0, k: 0 },
    sock_filter { code: 0x35, jt: 0, jf: 1, k: 0x4000_0000 },
    sock_filter {
        code: 0x06,
        jt: 0,
        jf: 0,
        k: libc::SECCOMP_RET_ERRNO + libc::ENOSYS.unsigned_abs(),
    },
    sock_filter { code: 0x06, jt: 0, jf: 0, k: libc::SECCOMP_RET_ALLOW },
];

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
    exec: Vec<PathBuf>,
    keep: Vec<String>,
    set: Vec<(String, String)>,
    landlock: Landlock,
    unfiltered: bool,
    net: bool,
    shared_tmp: bool,
    log: (PathBuf, String),
    /// Made before the filter: it sends each log line, because `socket` is denied later.
    log_socket: Option<UnixDatagram>,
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

/// The device and the inode of a file.
type Id = (u64, u64);

/// What the walk to a path found.
#[derive(Default)]
struct Found {
    /// `None` when a part does not exist.
    file: Option<File>,
    /// Each folder from the root to the file with no link, and the file.
    chain: Vec<Id>,
    /// Each folder and file that the walk was in, also those that it left by a link or by `..`.
    seen: Vec<Id>,
    /// Without a file, the parts that are left. The first of them does not exist.
    missing: Vec<OsString>,
}

impl Found {
    /// True when `way`, a list of `inner`, passes this file, or when both end at the same missing part.
    fn holds(&self, inner: &Self, way: &[Id]) -> bool {
        let last = self.chain.last();
        match self.file {
            Some(_) => last.is_some_and(|id| way.contains(id)),
            None => inner.chain.last() == last && inner.missing.starts_with(&self.missing),
        }
    }
}

/// The byte offset in a file where a check failed, and the check.
type Bad = (usize, &'static str);

type Value<'a> = Spanned<DeValue<'a>>;

/// Puts the shell into restricted mode when `shell_name` or the options ask for it. `reads_stdin`:
/// the command line gives no command and no script; then `SSH_ORIGINAL_COMMAND` is the command,
/// which the function gives. The error is the exit status of a refusal.
pub(crate) fn enter(
    shell_name: &OsStr,
    inv: &Invocation<'_>,
    options: &mut Options,
    reads_stdin: bool,
) -> Result<Option<String>, u8> {
    let base = shell_name.as_bytes().rsplit(|&b| b == b'/').next().unwrap_or_default();
    // A login shell has a `-` before its name.
    let base = base.strip_prefix(b"-").unwrap_or(base);
    let named = base.strip_prefix(b"rpsh-");
    if !(inv.restricted || inv.profile.is_some() || named.is_some() || base == b"rpsh") {
        return Ok(None);
    }
    // Landlock checks an open only. Now each descriptor is one of the launcher: the shell opens its
    // own later. `close_on_exec` is what `seal` needs, so a kernel without it refuses the start.
    sys::close_inherited().and_then(|()| sys::close_on_exec(Vec::new())).map_err(|err| {
        refuse((0, 0), &format_args!("inherited descriptors stay open: {}", sys::error_text(&err)))
    })?;
    let ssh = if reads_stdin { std::env::var_os("SSH_ORIGINAL_COMMAND") } else { None };
    if ssh.is_some() {
        options.interactive = inv.interactive == Some(true);
    }
    // What the shell does in place of a script, with the rights of the user.
    let acts = [
        ("--ctl", inv.ctl.is_some()),
        ("--init-config", inv.init_config),
        ("--update-completions", inv.update_completions),
    ];
    let act = acts.into_iter().find(|&(_, given)| given);
    let usable = select(inv.profile.or(named)).and_then(|profile| {
        if inv.traces.iter().any(|&(option, _)| option == "--trace") {
            Err("--trace is not allowed".to_owned())
        } else if let Some((option, _)) = act {
            Err(format!("{option} is not allowed"))
        // With no command and no script, the shell reads commands from standard input.
        } else if profile.interactive || !(options.interactive || reads_stdin && ssh.is_none()) {
            Ok(profile)
        } else {
            Err(format!("profile `{}` is not interactive", profile.name))
        }
    });
    let mut profile = usable.map_err(|reason| refuse((0, 0), &reason))?;
    let user = sys::real_user().unwrap_or_default().0;
    let user = user.unwrap_or_else(|| sys::user_ids()[0].to_string());
    let (name, user) = (profile.name.as_bytes().escape_ascii(), user.as_bytes().escape_ascii());
    // `authpriv.info`.
    profile.log = (location().2, format!("<86>psh: profile={name} user={user} allowed="));
    profile.log_socket = UnixDatagram::unbound()
        .and_then(|out| out.set_write_timeout(Some(Duration::from_secs(1))).map(|()| out))
        .and_then(|out| high(out.into()).map(UnixDatagram::from))
        .map_err(|error| drop(writeln!(io::stderr(), "psh: restricted: no log socket: {error}")))
        .ok();
    // The mode is decided once, so nothing set the profile before.
    drop(PROFILE.set(profile));
    // No file of the user is read.
    (options.restricted, options.pure, options.allexport) = (true, true, false);
    let Some(ssh) = ssh else { return Ok(None) };
    if let Some(text) = ssh.to_str().filter(|text| is_plain(text)) {
        return Ok(Some(text.to_owned()));
    }
    log(false, &[ssh.into_vec()]);
    Err(refuse((0, 0), &"SSH_ORIGINAL_COMMAND is not one command of plain words"))
}

/// True when `text` is one simple command of literal words: nothing in it expands, and nothing
/// starts a second command.
fn is_plain(text: &str) -> bool {
    let parse = psh_syntax::parse(text);
    // A newline also in quotes.
    !text.contains('\n')
        && parse.errors.is_empty()
        && !parse.program.commands.is_empty()
        && parse.tokens.iter().all(|token| {
            let word = text.get(token.span.start..token.span.end).unwrap_or_default();
            matches!(
                token.kind,
                TokenKind::Blank
                    | TokenKind::Escape
                    | TokenKind::SingleQuoted
                    | TokenKind::DoubleQuote
                    | TokenKind::QuotedText
            ) || token.kind == TokenKind::Word && !word.contains(['$', '~', '*', '?', '[', '{'])
        })
}

/// The environment of the shell, as `name=value` entries. In restricted mode the process keeps
/// only the variables of `env.keep` that are not protected, and then come the pairs of `env.set`.
pub(crate) fn environment() -> Vec<Vec<u8>> {
    let profile = PROFILE.get();
    if let Some(profile) = profile {
        sys::keep_env(|name| {
            !is_protected(name.as_bytes()) && profile.keep.iter().any(|kept| name == kept.as_str())
        });
    }
    let kept =
        std::env::vars_os().map(|(name, value)| [name.as_bytes(), b"=", value.as_bytes()].concat());
    let set = profile.into_iter().flat_map(|profile| &profile.set);
    kept.chain(set.map(|(name, value)| format!("{name}={value}").into_bytes())).collect()
}

/// In restricted mode, the environment of each program: the variables of `env.keep` and
/// `env.set`, whatever the shell does with its own variables.
pub(crate) fn program_environment() -> Option<Vec<CString>> {
    let set = &PROFILE.get()?.set;
    // After `environment`, the process has the kept variables only.
    let mut all: BTreeMap<_, _> = std::env::vars_os().collect();
    all.extend(set.iter().map(|(name, value)| (name.into(), value.into())));
    let entry = |(name, value): (OsString, OsString)| {
        CString::new([name.into_vec(), value.into_vec()].join(&b'=')).ok()
    };
    Some(all.into_iter().filter_map(entry).collect())
}

/// In restricted mode, puts the layers of the profile on the shell and on each process that it
/// starts. Nothing can remove them. The error is the exit status of a refusal.
pub(crate) fn confine() -> Result<(), u8> {
    let Some(profile) = PROFILE.get() else { return Ok(()) };
    profile.confine().map_err(|reason| refuse((0, 0), &reason))
}

/// The programs of the `default` filter. A call that none of them names runs.
fn filters(unix: bool) -> Result<[BpfProgram; 3], seccompiler::Error> {
    let arch = std::env::consts::ARCH.try_into()?;
    // The kernel reads 32 bits of each argument that is compared here.
    let is = |arg, op, value| SeccompCondition::new(arg, SeccompCmpArgLen::Dword, op, value);
    let mut denied: BTreeMap<i64, Vec<SeccompRule>> =
        DENIED_CALLS.iter().map(|&call| (call, Vec::new())).collect();
    let flags = NAMESPACES.iter().map(|&flag| {
        let flag = u64::from(flag.unsigned_abs());
        SeccompRule::new(vec![is(0, SeccompCmpOp::MaskedEq(flag), flag)?])
    });
    denied.insert(libc::SYS_clone, flags.collect::<Result<_, _>>()?);
    let requests = DENIED_REQUESTS
        .iter()
        .map(|&request| SeccompRule::new(vec![is(1, SeccompCmpOp::Eq, request)?]));
    denied.insert(libc::SYS_ioctl, requests.collect::<Result<_, _>>()?);
    // Not `PER_LINUX`, and not the value that only asks for the persona.
    let other = vec![is(0, SeccompCmpOp::Ne, 0)?, is(0, SeccompCmpOp::Ne, 0xffff_ffff)?];
    denied.insert(libc::SYS_personality, vec![SeccompRule::new(other)?]);
    let family = |op, family: libc::c_int| is(0, op, family.unsigned_abs().into());
    // The other bits of the type are flags.
    let kind = |kind: libc::c_int| is(1, SeccompCmpOp::MaskedEq(0xf), kind.unsigned_abs().into());
    // A family that no key of a profile means, such as `AF_VSOCK`, reaches past `net`.
    let known = [libc::AF_UNIX, libc::AF_INET, libc::AF_INET6, libc::AF_NETLINK];
    let unknown = known.map(|known| family(SeccompCmpOp::Ne, known)).into_iter();
    let unknown = SeccompRule::new(unknown.collect::<Result<_, _>>()?)?;
    // libc lists the interfaces with `NETLINK_ROUTE`.
    let route = is(2, SeccompCmpOp::Ne, libc::NETLINK_ROUTE.unsigned_abs().into())?;
    let netlink = vec![family(SeccompCmpOp::Eq, libc::AF_NETLINK)?, route];
    // The kernel makes an `AF_PACKET` socket of this old form.
    let packet = vec![family(SeccompCmpOp::Eq, libc::AF_INET)?, kind(SOCK_PACKET)?];
    let mut sockets = vec![unknown.clone(), SeccompRule::new(netlink)?, SeccompRule::new(packet)?];
    // `AF_SMC` is also a protocol of both IP families.
    for ip in [libc::AF_INET, libc::AF_INET6] {
        let smc = vec![family(SeccompCmpOp::Eq, ip)?, is(2, SeccompCmpOp::Eq, IPPROTO_SMC)?];
        sockets.push(SeccompRule::new(smc)?);
    }
    let mut pairs = vec![unknown];
    // Before Landlock ABI 9 nothing else stops a connect to the socket of another shell. A stream
    // pair from `socketpair` and a descriptor that the shell passes on still work.
    if unix {
        let af_unix = || family(SeccompCmpOp::Eq, libc::AF_UNIX);
        sockets.push(SeccompRule::new(vec![af_unix()?])?);
        // A datagram pair can connect again, to `/dev/log` for one; a stream pair can not.
        pairs.push(SeccompRule::new(vec![af_unix()?, kind(libc::SOCK_DGRAM)?])?);
    }
    denied.insert(libc::SYS_socket, sockets);
    denied.insert(libc::SYS_socketpair, pairs);
    let program = |calls, error: libc::c_int| {
        let fail = SeccompAction::Errno(error.unsigned_abs());
        BpfProgram::try_from(SeccompFilter::new(calls, SeccompAction::Allow, fail, arch)?)
    };
    // A filter can not read the flags of `clone3`, which are in memory; libc then uses `clone`.
    let clone3 = BTreeMap::from([(libc::SYS_clone3, Vec::new())]);
    Ok([NO_X32.to_vec(), program(clone3, libc::ENOSYS)?, program(denied, libc::EPERM)?])
}

/// Puts the `default` filter on the process. It also sets `no_new_privs`. `unix`: the filter
/// denies `socket(AF_UNIX)`.
fn filter_calls(unix: bool) -> Result<(), seccompiler::Error> {
    filters(unix)?.iter().try_for_each(|program| apply_filter(program))
}

/// True when the level takes what the kernel has. Before ABI 3 a program can truncate a file
/// that it must not write.
fn enough(level: &Landlock, kernel: LandlockStatus) -> bool {
    let truncate = |abi| abi >= ABI::V3;
    !matches!(level, Landlock::Required)
        || matches!(kernel, LandlockStatus::Available { effective_abi, .. } if truncate(effective_abi))
}

/// True when Landlock does not check the connect to a socket file.
fn no_socket_rule(abi: ABI) -> bool {
    abi < ABI::V9
}

/// Sends the line of the command `argv` to syslog.
pub(crate) fn log(allowed: bool, argv: &[Vec<u8>]) {
    let Some(profile) = PROFILE.get() else { return };
    let ((socket, head), Some(out)) = (&profile.log, &profile.log_socket) else { return };
    let mut line = format!("{head}{} argv=", if allowed { "yes" } else { "no" }).into_bytes();
    line.extend(argv.join(&b' ').escape_ascii().take(1024));
    // The log is a record, not a layer: the command runs also when no one takes the line.
    drop(out.send_to(&line, socket));
}

/// True in restricted mode when `fd` is no standard stream and no descriptor that the script opened:
/// it can be the log socket, or one that a module of the user database keeps.
pub(crate) fn holds(fd: RawFd) -> bool {
    fd > 2 && PROFILE.get().is_some() && !opened().contains(&fd)
}

/// The descriptors that the script opened. The caller puts them back after a command that has
/// redirections.
pub(crate) fn opened() -> MutexGuard<'static, Vec<RawFd>> {
    OPENED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Keeps each descriptor that [`holds`] is true for from the program that runs next.
pub(crate) fn seal() -> io::Result<()> {
    if PROFILE.get().is_some() { sys::close_on_exec(opened().clone()) } else { Ok(()) }
}

/// True when restricted mode refuses the pipeline at `span` of `src`: no part of it starts.
pub(crate) fn pipeline(sh: &Shell, src: &str, span: Span) -> bool {
    let refused = PROFILE.get().is_some_and(|profile| !profile.pipes);
    if refused {
        log(false, &[src.get(span.start..span.end).unwrap_or_default().into()]);
    }
    refused && forbid(sh, src, span.start, "a pipeline")
}

/// The file that runs for the command `argv`, whose search found `path`. In restricted mode it is
/// the file that a line of `commands` permits, with its links resolved, so that the file that is
/// checked is the one that runs. The error is the status of a refusal.
pub(crate) fn program(
    sh: &Shell,
    src: &str,
    offset: usize,
    argv: &[Vec<u8>],
    path: Option<PathBuf>,
) -> Result<Option<PathBuf>, u8> {
    let Some(profile) = PROFILE.get() else { return Ok(path) };
    let file = path.and_then(|path| resolve(&path)).filter(|file| profile.permits(file, argv));
    log(file.is_some(), argv);
    if file.is_none() {
        let name = String::from_utf8_lossy(argv.first().map_or(&[][..], Vec::as_slice));
        forbid(sh, src, offset, &name);
        return Err(1);
    }
    Ok(file)
}

/// What the message of a failed start of the program `path` adds when Landlock is the reason: the modes of
/// the file and of each interpreter permit the start.
pub(crate) fn why_denied(err: &io::Error, path: &CStr) -> &'static str {
    let program = PathBuf::from(OsStr::from_bytes(path.to_bytes()));
    // The kernel follows at most 5 `#!` lines, and the last program can have a loader.
    let mut files = successors(Some(program), |file| interpreter(file).ok()?).take(7);
    let denied = err.kind() == io::ErrorKind::PermissionDenied;
    if denied && LANDLOCKED.load(Ordering::Relaxed) && files.all(|file| sys::is_executable(&file)) {
        ": paths.exec does not list it or its interpreter"
    } else {
        ""
    }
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

/// Says why the shell, or a construct at the position `at`, does not run. Gives the exit status.
fn refuse(at: (usize, usize), reason: &dyn Display) -> u8 {
    if !json_error("restricted", at, "", 1, reason) {
        // A message that can not be written has nowhere else to go.
        let text = format!("psh: restricted: {reason}\n");
        drop(io::stderr().write_all(&lines_for(2, text.as_bytes())));
    }
    1
}

/// True in restricted mode: `what`, at `offset` of `src`, must not run, and a line says so.
pub(crate) fn forbid(sh: &Shell, src: &str, offset: usize, what: &str) -> bool {
    if sh.options.restricted {
        refuse(position(src, offset), &format_args!("{what} is not allowed"));
    }
    sh.options.restricted
}

/// Like `forbid`, for a part of a command, which fails with an error: [`settle`] writes the line
/// and gives the command its status.
pub(crate) fn deny(options: &Options, what: &str) -> bool {
    if options.restricted {
        *DENIED.lock().unwrap_or_else(PoisonError::into_inner) = Some(what.to_owned());
    }
    options.restricted
}

/// True when the next error is the one of a refusal, which has its own line.
pub(crate) fn is_denied() -> bool {
    DENIED.lock().unwrap_or_else(PoisonError::into_inner).is_some()
}

/// The result of the command at `offset` of `src`, which ended with `result`.
pub(crate) fn settle(src: &str, offset: usize, result: Exec) -> Exec {
    let denied = DENIED.lock().unwrap_or_else(PoisonError::into_inner).take();
    let Some(what) = denied else { return result };
    refuse(position(src, offset), &format_args!("{what} is not allowed"));
    Ok(1)
}

/// True when the built-in with the words `argv` must not run: it runs a text as code, it defines
/// an alias, or it reads a file that the profile does not list.
pub(crate) fn builtin(
    sh: &Shell,
    src: &str,
    offset: usize,
    builtin: Builtin,
    argv: &[Vec<u8>],
) -> bool {
    let code = matches!(
        builtin,
        Builtin::Dot | Builtin::Source | Builtin::Eval | Builtin::Exec | Builtin::Fc
    );
    let defines = |arg: &Vec<u8>| arg.iter().skip(1).any(|&b| b == b'=');
    let alias = builtin == Builtin::Alias && argv.iter().skip(1).any(defines);
    let name = String::from_utf8_lossy(argv.first().map_or(&[][..], Vec::as_slice));
    #[cfg(feature = "data")]
    let unlisted = crate::data::unlisted(sh, argv);
    #[cfg(not(feature = "data"))]
    let unlisted = None::<String>;
    let what = if alias { "an alias definition" } else { &name };
    let what = unlisted.as_deref().unwrap_or(what);
    let refused = (code || alias || unlisted.is_some()) && forbid(sh, src, offset, what);
    if !changes_folder(builtin) {
        log(!refused, argv);
    }
    refused
}

/// True for the built-ins that log after they run: only then is the folder decided.
pub(crate) const fn changes_folder(builtin: Builtin) -> bool {
    matches!(builtin, Builtin::Cd | Builtin::Pushd | Builtin::Popd)
}

/// Set by [`forbid_folder`], taken by [`log_folder`].
static FOLDER_REFUSED: AtomicBool = AtomicBool::new(false);

/// [`forbid`] for a folder of the profile's `paths` that a `cd` leaves out.
pub(crate) fn forbid_folder(sh: &Shell, src: &str, offset: usize, what: &str) {
    FOLDER_REFUSED.store(forbid(sh, src, offset, what), Ordering::Relaxed);
}

/// The one line of a `cd`, `pushd` or `popd` with the words `argv`, after it ran.
pub(crate) fn log_folder(argv: &[Vec<u8>]) {
    log(!FOLDER_REFUSED.swap(false, Ordering::Relaxed), argv);
}

/// True when the variable `name` must keep its value and attributes.
pub(crate) fn variable(sh: &Shell, name: &[u8]) -> bool {
    let what = || format!("a change of {}", String::from_utf8_lossy(name));
    is_protected(name) && deny(&sh.options, &what())
}

/// True when restricted mode refuses to export `name`: only the policy gives a program its
/// environment.
pub(crate) fn export(sh: &Shell, name: &[u8]) -> bool {
    let what = || format!("an export of {}", String::from_utf8_lossy(name));
    sh.options.restricted && deny(&sh.options, &what())
}

/// True when restricted mode refuses the assignments before the command `name`, which is a
/// program or can start one.
pub(crate) fn prefix(
    sh: &Shell,
    src: &str,
    offset: usize,
    name: &[u8],
    builtin: Option<Builtin>,
) -> bool {
    let what = || format!("an assignment before {}", String::from_utf8_lossy(name));
    matches!(builtin, None | Some(Builtin::Command)) && forbid(sh, src, offset, &what())
}

fn is_protected(name: &[u8]) -> bool {
    PROTECTED.contains(&name) || name.starts_with(b"LD_")
}

/// True when `redirect` to the file `path` must not be performed: it opens a file that the profile
/// does not list. A duplication opens none.
pub(crate) fn redirect(sh: &Shell, src: &str, redirect: &Redirect, path: &[u8]) -> bool {
    let RedirectKind::File(op, _) = redirect.kind else { return false };
    if matches!(op, RedirectOp::DupInput | RedirectOp::DupOutput) || !sh.options.restricted {
        return false;
    }
    let shown = String::from_utf8_lossy(path);
    !listed(path, op != RedirectOp::Input)
        && forbid(sh, src, redirect.span.start, &format!("a redirection of {shown}"))
}

/// True in restricted mode for a folder that `paths.read` does not list.
pub(crate) fn is_closed(sh: &Shell, folder: &Path) -> bool {
    sh.options.restricted && folder.is_dir() && !listed(folder.as_os_str().as_bytes(), false)
}

/// True when the profile lists the file or folder `path`, or a folder that holds it, in
/// `paths.write` (`write`) or `paths.read`.
pub(crate) fn listed(path: &[u8], write: bool) -> bool {
    // shortcut: a link that changes between this check and the open is not seen; only the
    // Landlock layer closes that, so a profile that has it off keeps the race.
    let found = resolve(Path::new(OsStr::from_bytes(path)));
    let paths = PROFILE.get().map(|p| if write { &p.write } else { &p.read });
    found.is_some_and(|found| {
        paths.into_iter().flatten().filter_map(|one| real(one)).any(|p| found.starts_with(p))
    })
}

/// [`real`] of `path`, which can be relative to the current folder.
fn resolve(path: &Path) -> Option<PathBuf> {
    real(&std::env::current_dir().ok()?.join(path))
}

/// The file that the kernel reaches by the absolute `path`, with each link resolved in the part
/// that exists. `None` when that is not known: a link to nothing, which an open can create
/// anywhere, or `..` after a part that does not exist.
fn real(path: &Path) -> Option<PathBuf> {
    match fs::canonicalize(path) {
        Ok(found) => Some(found),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            let found = real(path.parent()?)?.join(path.file_name()?);
            (!found.is_symlink()).then_some(found)
        }
        Err(_) => None,
    }
}

/// [`walk`] to a listed `path`, with only the links of `root` followed.
fn open_fixed(path: &Path, root: u32) -> io::Result<Found> {
    walk(path, Some(root), None)
}

/// Opens `path` one part at a time, so that the rule of Landlock is built from the object that was
/// checked: a rename and a new link between the check and the rule change nothing.
///
/// With `root`, a link that a user can change is an error. A link that `root` owns, in a folder that
/// `root` owns and that no one else can write, is followed: `/bin` is one on many systems. Without `root`
/// each link is followed, and a path that the kernel can not follow is a missing one. The walk ends in the
/// folder `end`, as if it was empty.
fn walk(path: &Path, root: Option<u32>, end: Option<Id>) -> io::Result<Found> {
    let flags = OFlag::O_PATH.union(OFlag::O_NOFOLLOW).union(OFlag::O_CLOEXEC);
    // Only the open of a folder mounts what an automount has there. A link is no folder.
    let step = |at: &File, name: &OsStr| {
        match openat(at, name, flags.union(OFlag::O_DIRECTORY), Mode::empty()) {
            Err(Errno::ENOTDIR) => openat(at, name, flags, Mode::empty()),
            opened => opened,
        }
        .map(File::from)
    };
    let top = || openat(AT_FDCWD, "/", flags, Mode::empty()).map(File::from);
    let mut todo = Vec::new();
    push_parts(&mut todo, path);
    let (mut cur, mut links) = (top()?, 0);
    let first = vec![id(&cur.metadata()?)];
    let mut found = Found { chain: first.clone(), seen: first.clone(), ..Found::default() };
    while let Some(part) = todo.pop() {
        let next = match step(&cur, &part) {
            _ if found.chain.last() == end.as_ref() => None,
            Ok(next) => Some((next.metadata()?, next)),
            Err(Errno::ENOENT) => None,
            Err(Errno::ENOTDIR | Errno::EACCES | Errno::ELOOP) if root.is_none() => None,
            Err(err) => return Err(err.into()),
        };
        // 40 is the limit of the kernel for `ELOOP`.
        let next = next.filter(|(meta, _)| root.is_some() || links < 40 || !meta.is_symlink());
        let Some((meta, next)) = next else {
            todo.push(part);
            found.missing = todo.into_iter().rev().collect();
            return Ok(found);
        };
        if !meta.is_symlink() {
            if part == ".." {
                found.chain.truncate(found.chain.len().saturating_sub(2));
            }
            found.chain.push(id(&meta));
            found.seen.push(id(&meta));
            cur = next;
            continue;
        }
        let folder = cur.metadata()?;
        links += 1;
        let fixed = |owner| [meta.uid(), folder.uid()] == [owner; 2] && folder.mode() & 0o022 == 0;
        if !root.is_none_or(fixed) || links > 40 {
            return Err(io::Error::other("a symbolic link"));
        }
        let target = readlinkat(&next, "")?;
        if Path::new(&target).is_absolute() {
            cur = top()?;
            found.chain.clone_from(&first);
        }
        push_parts(&mut todo, Path::new(&target));
    }
    // `components` drops a trailing slash and dot, which only a folder takes.
    let bytes = path.as_os_str().as_bytes();
    let folder_only = bytes.ends_with(b"/") || bytes.ends_with(b"/.");
    if folder_only && !cur.metadata()?.is_dir() {
        return if root.is_some() { Err(io::Error::other("not a folder")) } else { Ok(found) };
    }
    found.file = Some(cur);
    Ok(found)
}

/// Pushes the parts of `path` in reverse, so that `pop` gives them in order.
fn push_parts(todo: &mut Vec<OsString>, path: &Path) {
    let parts = path.components().rev().filter_map(|part| match part {
        Component::Normal(name) => Some(name.to_owned()),
        Component::ParentDir => Some("..".into()),
        Component::Prefix(_) | Component::RootDir | Component::CurDir => None,
    });
    todo.extend(parts);
}

fn id(meta: &fs::Metadata) -> Id {
    (meta.dev(), meta.ino())
}

/// What is at each of the listed `paths` in the namespaces of the shell. `seen` is the walk before
/// them, which counts: it knew the owner of each link. But it ended in the folder `tmp`, which a private
/// `/tmp` hides.
fn settle_listed(
    paths: &[PathBuf],
    seen: Vec<io::Result<Found>>,
    tmp: Option<Id>,
) -> Result<Vec<Found>, String> {
    let settle = |(path, first): (&PathBuf, io::Result<Found>)| {
        let hidden = |found: &Found| tmp.is_some() && found.chain.last() == tmp.as_ref();
        let again = |found| if hidden(&found) { open_fixed(path, 0) } else { Ok(found) };
        first.and_then(again).map_err(|err| failed(path, &err))
    };
    paths.iter().zip(seen).map(settle).collect()
}

/// The rules of `access` for the files `found`, as `path_beneath_rules` makes them for paths. Landlock
/// leaves the rights of a folder out for a file.
fn beneath(
    found: &[Found],
    access: BitFlags<AccessFs>,
) -> impl Iterator<Item = Result<PathBeneath<&File>, RulesetError>> {
    let files = found.iter().filter_map(|found| found.file.as_ref());
    files.map(move |file| Ok(PathBeneath::new(file, access)))
}

/// The program that the kernel starts to run the file `path`: the one of its `#!` line, or the
/// loader of an ELF file. A relative one gives nothing: the current folder would choose the file.
fn interpreter(path: &Path) -> io::Result<Option<PathBuf>> {
    // The open of a pipe must not wait for a writer.
    let flags = OFlag::O_NONBLOCK.bits();
    let file = match OpenOptions::new().read(true).custom_flags(flags).open(path) {
        // The mode of the program permits the user to execute it only.
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied => return Ok(None),
        opened => opened?,
    };
    // The kernel reads this much of a `#!` line.
    let mut head = [0; 256];
    let size = file.read_at(&mut head, 0)?;
    let head = head.get(..size).unwrap_or_default();
    let name = head.strip_prefix(b"#!").map_or_else(
        || loader(&file, head),
        |line| {
            let line = line.split(|&b| b == b'\n').next()?.trim_ascii_start();
            Some(line.split(|b| b" \t\0".contains(b)).next()?.to_vec())
        },
    );
    Ok(name.map(|name| PathBuf::from(OsString::from_vec(name))).filter(|name| name.is_absolute()))
}

/// The path in the `PT_INTERP` header of the ELF `file`, which starts with `head`.
fn loader(file: &File, head: &[u8]) -> Option<Vec<u8>> {
    const PT_INTERP: u64 = 3;
    let number = |bytes: &[u8], at: usize, size: usize| {
        let mut value = [0; 8];
        value.get_mut(..size)?.copy_from_slice(bytes.get(at..)?.get(..size)?);
        Some(u64::from_le_bytes(value))
    };
    // shortcut: 64-bit little-endian files only, as each target of psh has; a 32-bit program needs
    // its loader in `paths.exec`.
    head.strip_prefix(b"\x7fELF\x02\x01")?;
    let (table, count) = (number(head, 32, 8)?, usize::try_from(number(head, 56, 2)?).ok()?);
    // The kernel takes no other size of an entry, and at most 64 KiB of them.
    (table..u64::MAX).step_by(56).take(count.min(1170)).find_map(|at| {
        let mut entry = [0; 56];
        file.read_exact_at(&mut entry, at).ok()?;
        if number(&entry, 0, 4)? != PT_INTERP {
            return None;
        }
        let size = usize::try_from(number(&entry, 32, 8)?).ok()?;
        // The limit of the kernel for a path.
        let mut name = vec![0; size.min(4096)];
        file.read_exact_at(&mut name, number(&entry, 8, 8)?).ok()?;
        name.split(|&b| b == 0).next().map(<[u8]>::to_vec)
    })
}

impl Profile {
    /// Puts the layers on the process, each before the one that would forbid it: Landlock
    /// forbids a mount, and the filter forbids `unshare`. The error is the reason of the refusal.
    fn confine(&self) -> Result<(), String> {
        // In a user namespace the files of root have the owner of no one, as those of each other user.
        let tmp = fs::metadata("/tmp").ok().filter(|_| !self.shared_tmp).map(|meta| id(&meta));
        let see = |paths: &[PathBuf]| paths.iter().map(|path| walk(path, Some(0), tmp)).collect();
        let (read, write, exec) = (see(&self.read), see(&self.write), see(&self.exec));
        self.isolate()?;
        let read = settle_listed(&self.read, read, tmp)?;
        let write = settle_listed(&self.write, write, tmp)?;
        let exec = settle_listed(&self.exec, exec, tmp)?;
        // A call that fails on a kernel with Landlock refuses the start at each level.
        let lost = |_: RulesetError| "landlock is not available".to_owned();
        let on = !matches!(self.landlock, Landlock::Off);
        let rules = on.then(|| self.rules(&read, &write)).transpose().map_err(lost)?;
        let rules = self.permit(&write, exec, rules)?;
        // ABI 9 stops the connect to a socket itself; without Landlock the filter would break
        // programs and protect no file.
        let mut unix = false;
        if let Some(rules) = rules {
            let kernel = rules.restrict_self().map_err(lost)?.landlock;
            if !enough(&self.landlock, kernel) {
                return Err("landlock is not available".to_owned());
            }
            if let LandlockStatus::Available { effective_abi, .. } = kernel {
                unix = no_socket_rule(effective_abi);
                LANDLOCKED.store(true, Ordering::Relaxed);
            }
        }
        if !self.unfiltered && filter_calls(unix).is_err() {
            return Err("seccomp is not available".to_owned());
        }
        Ok(())
    }

    /// Makes the namespaces of `net` and `tmp`.
    fn isolate(&self) -> Result<(), String> {
        let layers = match (self.net, self.shared_tmp) {
            (false, false) => "net and tmp",
            (false, true) => "net",
            (true, false) => "tmp",
            (true, true) => return Ok(()),
        };
        sys::unshare(!self.net, !self.shared_tmp).map_err(|err| {
            let why = sys::error_text(&err);
            format!("the namespaces of {layers} are not available: {why}")
        })?;
        if self.shared_tmp {
            return Ok(());
        }
        // The mount can cover the current folder, so that a relative path still reaches the real
        // `/tmp`: the shell enters the folder again by its path.
        std::env::current_dir().and_then(std::env::set_current_dir).map_err(|err| {
            format!("the current folder is not in the private /tmp: {}", sys::error_text(&err))
        })
    }

    /// Adds to `rules` the right to execute, for the programs of `commands`, the entries of `paths.exec`, found
    /// as `exec`, and what the kernel starts with each. The check is on the walk that opened the file of the
    /// rule, and at each level of Landlock: it refuses a program that the user could write or choose, because
    /// the way to it is through a path of `paths.write`, and an entry that is above such a path.
    fn permit(
        &self,
        write: &[Found],
        exec: Vec<Found>,
        mut rules: Option<RulesetCreated>,
    ) -> Result<Option<RulesetCreated>, String> {
        // The kernel reads the program that it starts.
        let run = make_bitflags!(AccessFs::{Execute | ReadFile});
        let commands = self.commands.iter().map(|(path, _)| ("commands", path.clone(), None));
        let entries = self.exec.iter().zip(exec);
        let entries = entries.map(|(path, found)| ("paths.exec", path.clone(), Some(found)));
        let mut todo: Vec<_> = commands.chain(entries).collect();
        // Most programs have the same loader. Two paths are equal when only one ends with a slash.
        let mut done = BTreeSet::new();
        while let Some((list, path, entry)) = todo.pop() {
            let listed = entry.is_some();
            if !listed && !done.insert(path.clone().into_os_string()) {
                continue;
            }
            let found = entry.map_or_else(|| walk(&path, None, None), Ok);
            let found = found.map_err(|err| failed(&path, &err))?;
            let shared = |(_, folder): &(_, &Found)| {
                folder.holds(&found, &found.seen) || listed && found.holds(folder, &folder.chain)
            };
            if let Some((folder, _)) = self.write.iter().zip(write).find(shared) {
                let (path, folder) = (path.display(), folder.display());
                return Err(format!("{path} of {list} overlaps {folder} of paths.write"));
            }
            let Some(file) = found.file else { continue };
            let regular = file.metadata().is_ok_and(|meta| meta.is_file());
            if regular {
                let next = interpreter(&path).map_err(|err| failed(&path, &err))?;
                todo.extend(next.map(|next| (list, next, None)));
            }
            // A folder of `commands` would open all that it holds.
            if regular || listed {
                let add = |made: RulesetCreated| made.add_rule(PathBeneath::new(file, run));
                rules = rules
                    .map(add)
                    .transpose()
                    .map_err(|err| format!("{}: {err}", path.display()))?;
            }
        }
        Ok(rules)
    }

    /// The rules of the Landlock layer, but those of the programs.
    fn rules(&self, read: &[Found], write: &[Found]) -> Result<RulesetCreated, RulesetError> {
        // The highest ABI that the crate knows. A kernel leaves out the rights that it lacks.
        let all = AccessFs::from_all(ABI::V10);
        // shortcut: the rule is for the socket that exists now. With ABI 9, a shell that runs when
        // syslog makes a new one loses its later lines; a socket opened before the layer and
        // kept open is the way out.
        // Abstract sockets and signals reach only the programs of this layer.
        Ruleset::default()
            .handle_access(all)?
            .scope(Scope::from_all(ABI::V10))?
            .create()?
            // `from_read` and `from_all` have the right to execute too.
            .add_rules(beneath(read, AccessFs::from_read(ABI::V10) & !AccessFs::Execute))?
            .add_rules(beneath(write, all & !AccessFs::Execute))?
            .add_rules(path_beneath_rules([&self.log.0], AccessFs::ResolveUnix))
    }

    /// True when a line of `commands` permits the program `file` with the words `argv`. The name
    /// must be the one of the line: a file with many names runs the program that its name says.
    fn permits(&self, file: &Path, argv: &[Vec<u8>]) -> bool {
        // A program gets each word up to a NUL.
        let mut words = argv.iter().map(|word| word.split(|&b| b == 0).next().unwrap_or_default());
        let name = words.next().and_then(|word| word.rsplit(|&b| b == b'/').next());
        let operands: Vec<&[u8]> = words.collect();
        self.commands.iter().any(|(path, patterns)| {
            path.file_name().map(OsStrExt::as_bytes) == name
                && real(path).is_some_and(|path| path == file)
                && fits(patterns, &operands)
        })
    }
}

/// True when pattern N matches argument N. A last pattern `*` matches zero or more arguments.
fn fits(patterns: &[String], args: &[&[u8]]) -> bool {
    let (fixed, rest) = match patterns.split_last() {
        Some((last, fixed)) if last == "*" => (fixed, true),
        _ => (patterns, false),
    };
    args.len() >= fixed.len()
        && (rest || args.len() == fixed.len())
        && fixed.iter().zip(args).all(|(pattern, arg)| {
            let mut field = Field::default();
            field.push(pattern.as_bytes(), Origin::Literal);
            // The options of the shell do not change what a policy means.
            Pattern::new(&field, &Options::default()).matches(arg)
        })
}

impl Rule {
    fn holds(&self, user: Option<&String>, groups: &[String]) -> bool {
        let is = |wanted: Option<bool>, found: bool| wanted.is_none_or(|wanted| wanted == found);
        self.user.as_ref().is_none_or(|names| user.is_some_and(|user| names.contains(user)))
            && self.group.as_ref().is_none_or(|names| names.iter().any(|n| groups.contains(n)))
            && is(self.ssh, sys::has_env(c"SSH_CONNECTION"))
            && is(self.tty, sys::is_tty(0))
            && is(self.ssh_command, sys::has_env(c"SSH_ORIGINAL_COMMAND"))
    }
}

/// The folder of the policy, the user that must own it and its files, and the socket of syslog.
fn location() -> (PathBuf, u32, PathBuf) {
    // For tests only: a package must have no way to another policy.
    #[cfg(feature = "test-hooks")]
    if let Some(root) = std::env::var_os("PSH_TEST_POLICY_ROOT") {
        let [user, _] = sys::user_ids();
        let root = PathBuf::from(root);
        let log = root.join("log");
        return (root, user, log);
    }
    ("/etc/pumice".into(), 0, "/dev/log".into())
}

/// The profiles of all policy files, in the order of selection.
fn load() -> Result<Vec<Profile>, String> {
    let (root, owner, _) = location();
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
fn open(path: &Path, owner: u32, folder: bool) -> Result<Option<File>, String> {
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
    let mut out = Profile { name: name.to_owned(), ..Profile::default() };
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
                    "exec" => out.exec = list(paths, absolute)?,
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
                    "seccomp" => {
                        out.unfiltered = match string(setting)?.as_str() {
                            "default" => false,
                            "off" => true,
                            _ => return Err((setting.span().start, "unknown seccomp list")),
                        }
                    }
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
