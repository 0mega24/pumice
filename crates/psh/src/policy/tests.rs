use super::*;
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::PermissionsExt as _;

// A file that root owns can not be made by a test.
#[test]
fn the_owner_is_checked_before_the_text() {
    let passwd = Path::new("/etc/passwd");
    // Root, but not in a build sandbox.
    let owner = fs::metadata(passwd).expect("metadata").uid();
    for (wanted, want) in [(owner, "line 1: not valid TOML"), (owner + 1, "not owned by user")] {
        let refused = add(passwd, wanted, &mut Vec::new()).expect_err("refused");
        assert!(refused.starts_with(&format!("/etc/passwd: {want}")), "{refused}");
    }
}

// A test can not make a kernel without Landlock.
#[test]
fn required_needs_a_kernel_that_limits_truncate() {
    let has = |effective_abi| LandlockStatus::Available { effective_abi, kernel_abi: None };
    let rows = [
        (Landlock::Required, LandlockStatus::NotImplemented, false),
        (Landlock::Required, LandlockStatus::NotEnabled, false),
        (Landlock::Required, has(ABI::V2), false),
        (Landlock::Required, has(ABI::V3), true),
        (Landlock::Required, has(ABI::V7), true),
        (Landlock::BestEffort, LandlockStatus::NotImplemented, true),
    ];
    for (level, kernel, want) in rows {
        assert_eq!(enough(&level, kernel), want, "{level:?} {kernel:?}");
    }
}

/// What the kernel does for `call` with `args`: the lowest value of the filter programs. Runs the
/// instructions that those use.
fn action<const N: usize>(call: libc::c_long, args: [u64; N]) -> u32 {
    action_with(true, call, args)
}

/// `action` for the filter with or without the `unix` rule.
fn action_with<const N: usize>(unix: bool, call: libc::c_long, args: [u64; N]) -> u32 {
    let arch: u32 = if cfg!(target_arch = "x86_64") { 0xc000_003e } else { 0xc000_00b7 };
    let head = [u32::try_from(call).expect("a call number").to_le_bytes(), arch.to_le_bytes()];
    // The number, the architecture, the instruction pointer and the arguments, with 0 for the others.
    let args = args.map(u64::to_le_bytes).concat();
    let data = [head.concat(), vec![0; 8], args, vec![0; 48]].concat();
    let run = |program: &BpfProgram| {
        let (mut next, mut value) = (0, 0);
        loop {
            let sock_filter { code, jt, jf, k } = program[next];
            let at = usize::try_from(k).expect("an offset");
            let jump = |yes| usize::from(if yes { jt } else { jf });
            next += 1;
            match code {
                0x05 => next += at,
                0x15 => next += jump(value == k),
                0x35 => next += jump(value >= k),
                0x20 => value = u32::from_le_bytes(*data[at..].first_chunk().expect("4 bytes")),
                0x54 => value &= k,
                0x06 => return k,
                _ => panic!("instruction {code:#x}"),
            }
        }
    };
    filters(unix).expect("the filters").iter().map(run).min().expect("a program")
}

// No program of a test makes these calls.
#[test]
fn the_filter_reads_the_numbers_and_the_arguments() {
    const RUN: u32 = 0x7fff_0000;
    const EPERM: u32 = 0x0005_0001;
    const ENOSYS: u32 = 0x0005_0026;
    let rows = [
        (467, [0, 0], EPERM),
        // `SIGCHLD`, as `fork` gives it, and with `CLONE_NEWNS`.
        (libc::SYS_clone, [0x11, 0], RUN),
        (libc::SYS_clone, [0x0002_0011, 0], EPERM),
        (libc::SYS_clone3, [0, 0], ENOSYS),
        // `TIOCGWINSZ`, `TIOCSTI` with bits that the kernel drops, and `TIOCLINUX`.
        (libc::SYS_ioctl, [0, 0x5413], RUN),
        (libc::SYS_ioctl, [0, 0x1_0000_5412], EPERM),
        (libc::SYS_ioctl, [0, 0x541c], EPERM),
        (libc::SYS_ioctl, [0, 0xaa00], EPERM), // `USERFAULTFD_IOC_NEW`.
        (libc::SYS_personality, [0, 0], RUN),
        (libc::SYS_personality, [0xffff_ffff, 0], RUN),
        (libc::SYS_personality, [0x0004_0000, 0], EPERM),
        // `AF_UNIX` and `AF_INET`.
        (libc::SYS_socket, [1, 0], EPERM),
        (libc::SYS_socket, [2, 0], RUN),
        // A datagram pair can connect again; a stream pair, with a flag in the type, can not.
        (libc::SYS_socketpair, [1, 2], EPERM),
        (libc::SYS_socketpair, [1, 0x8_0002], EPERM),
        (libc::SYS_socketpair, [1, 1], RUN),
        (libc::SYS_socketpair, [1, 5], RUN),
        (libc::SYS_socketpair, [2, 2], RUN),
        (0x4000_0000, [0, 0], ENOSYS), // `read` of x32.
    ];
    for (call, args, want) in rows {
        assert_eq!(action(call, args), want, "call {call} {args:x?}");
    }
}

// The kernel reads 32 bits of the family and the protocol, and the type without its flags.
#[test]
fn the_filter_knows_the_socket_families() {
    const RUN: u32 = 0x7fff_0000;
    const EPERM: u32 = 0x0005_0001;
    let rows = [
        (libc::SYS_socket, [2, 0x8_0001, 6], RUN),
        (libc::SYS_socket, [0x1_0000_0002, 1, 0], RUN),
        // `NETLINK_ROUTE`, `NETLINK_SOCK_DIAG` and `NETLINK_KOBJECT_UEVENT`.
        (libc::SYS_socket, [16, 0x8_0003, 0], RUN),
        (libc::SYS_socket, [16, 0x8_0003, 4], EPERM),
        (libc::SYS_socket, [16, 2, 0x1_0000_000f], EPERM),
        // `AF_PACKET` and `AF_VSOCK`.
        (libc::SYS_socket, [17, 3, 0], EPERM),
        (libc::SYS_socket, [0x1_0000_0028, 1, 0], EPERM),
        // `SOCK_PACKET` with `SOCK_CLOEXEC`.
        (libc::SYS_socket, [2, 0x8_000a, 0], EPERM),
        // SCTP, MPTCP and SMC, which is `AF_SMC` as a protocol of both IP families.
        (libc::SYS_socket, [2, 1, 132], RUN),
        (libc::SYS_socket, [10, 1, 262], RUN),
        (libc::SYS_socket, [2, 1, 256], EPERM),
        (libc::SYS_socket, [10, 0x8_0001, 0x1_0000_0100], EPERM),
        (libc::SYS_socketpair, [1, 1, 0], RUN),
        (libc::SYS_socketpair, [30, 1, 0], EPERM), // `AF_TIPC`.
    ];
    for (call, args, want) in rows {
        assert_eq!(action_with(false, call, args), want, "call {call} {args:x?}");
    }
}

#[test]
fn landlock_checks_a_socket_file_from_abi_9() {
    let rows = [(ABI::V8, true), (ABI::V9, false), (ABI::V10, false)];
    for (abi, want) in rows {
        assert_eq!(no_socket_rule(abi), want, "{abi:?}");
    }
}

// Landlock ABI 9 or no Landlock: the filter leaves `AF_UNIX` alone.
#[test]
fn the_filter_without_the_unix_rule_allows_unix_sockets() {
    const RUN: u32 = 0x7fff_0000;
    assert_eq!(action_with(false, libc::SYS_socket, [1, 0]), RUN);
    assert_eq!(action_with(false, libc::SYS_socketpair, [1, 2]), RUN);
}

// A test can not make a link that root owns, so the owner that counts as root is the user's.
#[test]
fn a_listed_path_follows_only_links_of_root_in_folders_of_root() {
    let dir = std::env::temp_dir().join(format!("psh-fixed-{}", std::process::id()));
    fs::create_dir_all(dir.join("real")).expect("folders");
    std::os::unix::fs::symlink("real", dir.join("link")).expect("link");
    // A chain of 40 links works, 41 do not (`ELOOP`), and a loop ends.
    for n in 0..41 {
        let target = if n == 0 { "real".into() } else { format!("c{}", n - 1) };
        std::os::unix::fs::symlink(target, dir.join(format!("c{n}"))).expect("link");
    }
    fs::write(dir.join("file"), b"").expect("file");
    std::os::unix::fs::symlink("b", dir.join("a")).expect("link");
    std::os::unix::fs::symlink("a", dir.join("b")).expect("link");
    let me = fs::metadata(&dir).expect("metadata").uid();
    let rows = [
        (dir.join("real"), me, true),
        (dir.join("link/x"), me, true),
        (dir.join("link"), me + 1, false),
        (dir.join("c38"), me, true),
        (dir.join("c39"), me, true),
        (dir.join("c40"), me, false),
        (dir.join("a"), me, false),
        // A slash or a dot after a part that is not a folder fails, as in the kernel.
        (dir.join("file/"), me, false),
        (dir.join("file/."), me, false),
        (dir.join("file/x"), me, false),
        (dir.join("link/"), me, true),
        (dir.join("real/"), me, true),
        (dir.join("real/."), me, true),
    ];
    for (path, root, want) in rows {
        assert_eq!(open_fixed(&path, root).is_ok(), want, "{path:?} {root}");
    }
    // The walk to a program has the same limit, and a program behind more links is a missing one.
    let program = |name| walk(&dir.join(name), None, None).expect("no error").file;
    assert!(program("c39").is_some() && program("c40").is_none() && program("a").is_none());
    let mut mode = fs::metadata(&dir).expect("metadata").permissions();
    mode.set_mode(0o777);
    fs::set_permissions(&dir, mode).expect("mode");
    assert!(open_fixed(&dir.join("link"), me).is_err(), "a folder that others write");
    fs::remove_dir_all(&dir).expect("remove");
}

// The walk before the namespaces counts, but not for what a private `/tmp` hides.
#[test]
fn a_path_in_the_private_tmp_is_walked_again() {
    let dir = std::env::temp_dir().join(format!("psh-settle-{}", std::process::id()));
    fs::create_dir_all(dir.join("a/b")).expect("folders");
    let ids = |path: &str| open_fixed(&dir.join(path), 0).expect("checked").chain;
    // `..` and a part that does not exist.
    for (path, same) in [("a/../a/b", "a/b"), ("a/b/../../..", ".."), ("a/none/x", "a")] {
        assert_eq!(ids(path), ids(same), "{path}");
    }
    assert_eq!(
        open_fixed(Path::new("/../.."), 0).expect("checked").chain.len(),
        1,
        "above the root"
    );
    // The path is gone in the namespace, so only the first walk has a file.
    let last = |path| ids(path).last().copied();
    for (tmp, kept) in [(None, true), (last("a"), false), (Some((0, 0)), true)] {
        let first = walk(&dir.join("a/b"), Some(0), tmp);
        let found = settle_listed(&[dir.join("gone")], vec![first], tmp).expect("settled");
        assert_eq!(found[0].file.is_some(), kept, "{tmp:?}");
    }
    let error = settle_listed(&[dir.join("a")], vec![Err(io::Error::other("first"))], None);
    assert!(error.is_err_and(|why| why.ends_with("a: first")), "the first error counts");
    fs::remove_dir_all(&dir).expect("remove");
}

// The user can have written the file: no header makes the shell panic or gives a relative path.
#[test]
fn the_interpreter_of_a_file_is_an_absolute_path_or_none() {
    let path = std::env::temp_dir().join(format!("psh-interpreter-{}", std::process::id()));
    let elf = |table: u64, name: &[u8]| {
        let table = table.to_le_bytes();
        let head = [b"\x7fELF\x02\x01", &[0; 26][..], &table, &[0; 16], &[2, 0], &[0; 6]].concat();
        // Two entries of 56 bytes: an empty one, and `PT_INTERP` with the name at 176.
        let size = name.len().to_le_bytes();
        let entry = [&[3, 0, 0, 0, 0, 0, 0, 0, 176][..], &[0; 23], &size, &[0; 16]].concat();
        [&head, &[0; 56][..], &entry, name].concat()
    };
    // `PT_INTERP` is the entry `last` of the table. The kernel takes 1170.
    let long = |last: u16| {
        let mut file = elf(64, b"/lib/ld.so\0");
        let entry = file.splice(120..176, [0; 56]).collect::<Vec<_>>();
        file.splice(56..58, (last + 1).to_le_bytes());
        file.resize(64 + usize::from(last) * 56, 0);
        [file, entry].concat()
    };
    let rows = [
        (long(1169), Some("/lib/ld.so")),
        (long(1170), None),
        (elf(64, b"/lib/ld.so\0"), Some("/lib/ld.so")),
        (elf(64, b"ld.so\0"), None),
        (elf(u64::MAX - 1, b"/lib/ld.so\0"), None),
        (elf(64, b"/lib/ld.so\0").split_at(130).0.to_vec(), None),
        (b"#! /bin/sh -e\n".to_vec(), Some("/bin/sh")),
        (b"#!bin/sh\n".to_vec(), None),
        (b"#!".to_vec(), None),
        (Vec::new(), None),
    ];
    for (bytes, want) in rows {
        fs::write(&path, &bytes).expect("write");
        let found = interpreter(&path).expect("read");
        assert_eq!(found.as_deref(), want.map(Path::new), "{bytes:?}");
    }
    // A program that the user can only execute starts; each other error refuses the start.
    fs::set_permissions(&path, fs::Permissions::from_mode(0o111)).expect("mode");
    assert_eq!(interpreter(&path).expect("no error"), None);
    fs::remove_file(&path).expect("remove");
    assert!(interpreter(&path).is_err(), "no file");
}

// The rule is built from the file that was checked: a rename and a new link change nothing.
#[test]
fn the_checked_folder_stays_the_one_that_the_rule_opens() {
    let dir = std::env::temp_dir().join(format!("psh-race-{}", std::process::id()));
    fs::create_dir_all(dir.join("plain")).expect("folders");
    fs::create_dir_all(dir.join("secret")).expect("folders");
    let me = fs::metadata(&dir).expect("metadata").uid();
    let file = open_fixed(&dir.join("plain"), me).expect("checked").file.expect("exists");
    fs::rename(dir.join("plain"), dir.join("moved")).expect("rename");
    std::os::unix::fs::symlink("secret", dir.join("plain")).expect("link");
    let opened = fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).expect("fd link");
    assert!(opened.ends_with("moved"), "{opened:?}");
    fs::remove_dir_all(&dir).expect("remove");
}
