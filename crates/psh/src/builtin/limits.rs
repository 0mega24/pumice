//! `umask`, `ulimit` and `times` (XCU 3, and 2.15 for `times`).

use std::fmt::Write as _;
use std::io;
use std::sync::OnceLock;

use super::{options, write_out};
use crate::shell::report;
use crate::sys::{self, Resource};
use crate::{exec, session};

/// `umask [-S] [mode]`: writes the file creation mask, or sets it. A mode is octal, or symbolic
/// as for `chmod` with `ugoa`, `+-=` and `rwx` or `ugo` to copy.
pub(super) fn umask(src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "umask", args, b"S") else {
        return 2;
    };
    let current = sys::umask(None) & 0o777;
    let Some(mode) = operands.first() else {
        let text = if letters.is_empty() { format!("{current:04o}\n") } else { symbolic(current) };
        return write_out(src, offset, "umask", text.as_bytes());
    };
    let numeric = mode.first().is_some_and(u8::is_ascii_digit);
    let mask = if numeric { octal(mode) } else { parse_symbolic(mode, current) };
    let Some(mask) = mask else {
        let kind = if numeric { "number" } else { "mode" };
        report(
            src,
            offset,
            format_args!("umask: Illegal {kind}: {}", String::from_utf8_lossy(mode)),
        );
        return 2;
    };
    let _ = sys::umask(Some(mask));
    0
}

fn octal(text: &[u8]) -> Option<u32> {
    text.iter().try_fold(0_u32, |acc, &b| {
        let digit = (b'0'..=b'7').contains(&b).then(|| u32::from(b - b'0'))?;
        acc.checked_mul(8)?.checked_add(digit)
    })
}

/// The mask as `u=rwx,g=rx,o=rx`: the permissions that the mask leaves.
fn symbolic(mask: u32) -> String {
    let perms = !mask & 0o777;
    let class = |shift: u32| {
        let bits = perms >> shift & 7;
        [(4, 'r'), (2, 'w'), (1, 'x')]
            .iter()
            .filter(|(bit, _)| bits & bit != 0)
            .map(|&(_, c)| c)
            .collect::<String>()
    };
    format!("u={},g={},o={}\n", class(6), class(3), class(0))
}

/// The mask that the symbolic `mode` gives, from the mask `current`. No `who` means `a`.
fn parse_symbolic(mode: &[u8], current: u32) -> Option<u32> {
    let mut perms = !current & 0o777;
    for clause in mode.split(|&b| b == b',') {
        let split = clause.iter().position(|b| !b"ugoa".contains(b)).unwrap_or(clause.len());
        let (who, mut actions) = clause.split_at(split);
        let who = who.iter().fold(0, |acc, w| {
            acc | match w {
                b'u' => 0o700,
                b'g' => 0o070,
                b'o' => 0o007,
                _ => 0o777,
            }
        });
        let who = if who == 0 { 0o777 } else { who };
        if actions.is_empty() {
            return None;
        }
        while let Some((&op, rest)) = actions.split_first() {
            let end = rest.iter().position(|b| b"+-=".contains(b)).unwrap_or(rest.len());
            let (spec, tail) = rest.split_at(end);
            let mut bits = 0;
            for &c in spec {
                bits |= match c {
                    b'r' => 0o444,
                    b'w' => 0o222,
                    b'x' => 0o111,
                    b'u' => (perms >> 6 & 7) * 0o111,
                    b'g' => (perms >> 3 & 7) * 0o111,
                    b'o' => (perms & 7) * 0o111,
                    _ => return None,
                };
            }
            bits &= who;
            match op {
                b'+' => perms |= bits,
                b'-' => perms &= !bits,
                b'=' => {
                    perms &= !who;
                    perms |= bits;
                }
                _ => return None,
            }
            actions = tail;
        }
    }
    Some(!perms & 0o777)
}

/// The letter, name in the `-a` table and unit of each limit, in the order of that table.
const LIMITS: [(u8, &str, Resource, u64); 12] = [
    (b't', "time(seconds)", Resource::RLIMIT_CPU, 1),
    (b'f', "file(blocks)", Resource::RLIMIT_FSIZE, 512),
    (b'd', "data(kbytes)", Resource::RLIMIT_DATA, 1024),
    (b's', "stack(kbytes)", Resource::RLIMIT_STACK, 1024),
    (b'c', "coredump(blocks)", Resource::RLIMIT_CORE, 512),
    (b'm', "memory(kbytes)", Resource::RLIMIT_RSS, 1024),
    (b'l', "locked memory(kbytes)", Resource::RLIMIT_MEMLOCK, 1024),
    (b'p', "process", Resource::RLIMIT_NPROC, 1),
    (b'n', "nofiles", Resource::RLIMIT_NOFILE, 1),
    (b'v', "vmemory(kbytes)", Resource::RLIMIT_AS, 1024),
    (b'w', "locks", Resource::RLIMIT_LOCKS, 1),
    (b'r', "rtprio", Resource::RLIMIT_RTPRIO, 1),
];

/// The resources and numbers of `--rlimit cpu=N,...`: bytes for a size, else the unit of the resource.
pub(crate) fn rlimits(text: &str) -> Option<Vec<(Resource, u64)>> {
    let one = |item: &str| {
        let (name, number) = item.split_once('=')?;
        let letter = match name {
            "cpu" => b't',
            "as" => b'v',
            "nofile" => b'n',
            "data" => b'd',
            "fsize" => b'f',
            "nproc" => b'p',
            _ => return None,
        };
        let limit = LIMITS.iter().find(|limit| limit.0 == letter)?;
        Some((limit.2, number.parse().ok()?))
    };
    text.split(',').map(one).collect()
}

/// A limit of `--limits`: its resource, its value as written, and the number.
pub(crate) type Limit = (Resource, String, u64);

/// The limits that the shell set for its session, each with the number that the kernel got.
static SESSION: OnceLock<Vec<Limit>> = OnceLock::new();

/// The limits of `--limits pids=N,memory=SIZE,file_size=SIZE`; none for `off`.
pub(crate) fn session(text: &str) -> Option<Vec<Limit>> {
    let one = |item: &str| {
        let (name, value) = item.split_once('=')?;
        let (resource, units) = match name {
            "pids" => (Resource::RLIMIT_NPROC, ""),
            "memory" => (Resource::RLIMIT_DATA, "KMGT"),
            "file_size" => (Resource::RLIMIT_FSIZE, "KMGT"),
            _ => return None,
        };
        let mut powers = (1..).zip(units.chars());
        let sized = powers.find_map(|(power, unit)| Some((value.strip_suffix(unit)?, power)));
        let (digits, power) = sized.unwrap_or((value, 0));
        let number = digits.bytes().all(|b| b.is_ascii_digit()).then(|| digits.parse().ok())??;
        let number = 1024_u64.pow(power).checked_mul(number).filter(|&number| number > 0)?;
        Some((resource, value.to_owned(), number))
    };
    if text == "off" { Some(Vec::new()) } else { text.split(',').map(one).collect() }
}

/// Sets the limits `asked`, and those of `--agent` that it does not name. Only soft limits, so that a command
/// can raise its own. A default is never above the soft limit that is there, so a nested shell adds nothing. One that
/// can not be set is left out.
pub(crate) fn start_session(asked: Option<Vec<Limit>>, agent: bool) -> io::Result<()> {
    let off = asked.as_ref().is_some_and(Vec::is_empty);
    let agent = agent && !off;
    let mut session_limits = asked.unwrap_or_default();
    let own = session_limits.len();
    for limit in session("pids=4096,file_size=64G").filter(|_| agent).into_iter().flatten() {
        if session_limits.iter().all(|one| one.0 != limit.0) {
            session_limits.push(limit);
        }
    }
    let mut set = Vec::new();
    for (index, (resource, text, number)) in session_limits.into_iter().enumerate() {
        match start_limit(resource, number, index < own) {
            Ok(Some(number)) => set.push((resource, text, number)),
            Err(err) if index < own => return Err(err),
            Ok(None) | Err(_) => {}
        }
    }
    let pids = set.iter().any(|limit| limit.0 == Resource::RLIMIT_NPROC);
    if pids {
        sys::share_limit();
    }
    if !off && (pids || exec::RUN_END.get().is_some()) {
        session::mark(pids);
    }
    let _first = SESSION.set(set);
    Ok(())
}

/// Sets one limit, and gives the number that the kernel got. `None` when a lower limit is there.
fn start_limit(resource: Resource, mut number: u64, own: bool) -> io::Result<Option<u64>> {
    let (soft, hard) = sys::limits(resource)?;
    if resource == Resource::RLIMIT_NPROC {
        // The kernel counts all tasks of the user, also those that `/proc` does not show in a container. The
        // tasks of the host are at least as many, and one read gives them.
        let tasks = host_tasks().ok_or_else(|| io::Error::other("pids needs /proc/loadavg"))?;
        number = number.saturating_add(tasks);
    }
    let value = if own { hard } else { soft }.map_or(number, |most| most.min(number));
    sys::set_limits(resource, Some(value), hard)?;
    Ok((value == number).then_some(number))
}

/// The number of tasks of the machine.
pub(crate) fn host_tasks() -> Option<u64> {
    std::fs::read_to_string("/proc/loadavg").ok()?.split(['/', ' ']).nth(4)?.parse().ok()
}

/// The value of the limit of `resource` in `--limits` and its number, while no other limit took its place.
pub(crate) fn of_session(resource: Resource) -> Option<(&'static str, u64)> {
    let (_, text, number) = SESSION.get()?.iter().find(|limit| limit.0 == resource)?;
    (sys::limits(resource).ok()?.0 == Some(*number)).then_some((text, *number))
}

/// `ulimit [-H|-S] [-a | -t -f -d -s -c -m -l -p -n -v -w -r] [limit]`: writes or sets a limit.
/// The last letter of a resource wins, and the default is `-f`. With neither `-H` nor `-S` a
/// limit is set for both and written for the soft limit.
pub(super) fn ulimit(src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "ulimit", args, b"HSatfdscmlpnvwr") else {
        return 2;
    };
    let flag = |letter: u8| letters.contains(&letter);
    let which = letters.iter().rfind(|&&l| !b"HSa".contains(&l)).copied().unwrap_or(b'f');
    if operands.len() > 1 || (flag(b'a') && !operands.is_empty()) {
        report(src, offset, "ulimit: too many arguments");
        return 2;
    }
    if flag(b'a') {
        return ulimit_all(src, offset, flag(b'H') && !flag(b'S'));
    }
    let Some(&(_, _, resource, unit)) = LIMITS.iter().find(|limit| limit.0 == which) else {
        return 2;
    };
    let (hard, soft) = (flag(b'H'), flag(b'S'));
    let current = match sys::limits(resource) {
        Ok(current) => current,
        Err(err) => return limit_error(src, offset, "getting", &err),
    };
    let Some(arg) = operands.first() else {
        let value = if hard && !soft { current.1 } else { current.0 };
        return write_out(src, offset, "ulimit", format!("{}\n", show(value, unit)).as_bytes());
    };
    let value = match arg.as_slice() {
        b"unlimited" => None,
        digits if !digits.is_empty() && digits.iter().all(u8::is_ascii_digit) => {
            let number = digits
                .iter()
                .fold(0_u64, |acc, &b| acc.saturating_mul(10).saturating_add(u64::from(b - b'0')));
            Some(number.saturating_mul(unit))
        }
        _ => {
            report(src, offset, "ulimit: bad number");
            return 2;
        }
    };
    let both = hard == soft;
    let new_soft = if both || soft { value } else { current.0 };
    let new_hard = if both || hard { value } else { current.1 };
    match sys::set_limits(resource, new_soft, new_hard) {
        Ok(()) => 0,
        Err(err) => limit_error(src, offset, "setting", &err),
    }
}

fn show(limit: Option<u64>, unit: u64) -> String {
    limit.map_or_else(|| "unlimited".to_owned(), |value| (value / unit).to_string())
}

fn limit_error(src: &str, offset: usize, what: &str, err: &io::Error) -> u8 {
    report(src, offset, format_args!("ulimit: error {what} limit ({})", sys::error_text(err)));
    2
}

/// `ulimit -a`: one line for each limit.
pub(super) fn ulimit_all(src: &str, offset: usize, hard: bool) -> u8 {
    let mut text = String::new();
    for (_, name, resource, unit) in LIMITS {
        let (soft_limit, hard_limit) = sys::limits(resource).unwrap_or_default();
        let value = show(if hard { hard_limit } else { soft_limit }, unit);
        let _ = writeln!(text, "{name:<20} {value}");
    }
    write_out(src, offset, "ulimit", text.as_bytes())
}

/// `times`: the user and system time of the shell, then of its children.
pub(super) fn times(src: &str, offset: usize) -> u8 {
    let clock = |micros: i64| {
        format!(
            "{}m{}.{:06}s",
            micros / 60_000_000,
            micros % 60_000_000 / 1_000_000,
            micros % 1_000_000
        )
    };
    let [own, children] = sys::cpu_times();
    let text = format!(
        "{} {}\n{} {}\n",
        clock(own[0]),
        clock(own[1]),
        clock(children[0]),
        clock(children[1])
    );
    write_out(src, offset, "times", text.as_bytes())
}
