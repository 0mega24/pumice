# 0001: Implementation language is Rust

Status: accepted, 2026-11-15

## Context

The shell needs job control (fork, process groups, terminal control, signals), an embedded Lua, a fish-like
line editor, static binaries for all Linux distros, cross-arch builds, and a memory-safe restricted mode.

## Options

| Option | Job control | Lua | Line editor | Static and cross | Memory safety |
|---|---|---|---|---|---|
| Rust | Good (`nix` crate) | `mlua` (5.4, LuaJIT, Luau, sandbox) | `reedline` | musl target | Yes |
| Go | Poor (runtime does not permit a raw fork) | gopher-lua (5.1 only) | Some | Very easy | Yes |
| C | Native | Native C API | Write it | Hard | No |
| Zig | Native | C API by hand | Write it | Easy | Partial |

## Decision

Use Rust, edition 2024. The crate is `pumice` and the binary is `psh`.

Planned crates (each needs its own record when it is added):

| Part | Crate | Note |
|---|---|---|
| Parser | none (hand-written) | Shell lexing depends on context. Use `brush` as a reference only. |
| Line editor | `reedline` | Hints, highlighting, menus, vi and emacs modes. |
| Lua | `mlua`, feature `lua54` + `vendored` | No system Lua. |
| Syscalls | `nix` | fork, exec, setpgid, tcsetpgrp, signals. |
| Arguments | `lexopt` | POSIX flags such as `-e` and `+e`. |
| Errors | `thiserror` | |
| SQL (feature `data`) | `rusqlite`, feature `bundled` | See 0004. |

## Consequences

- C dependencies (Lua, SQLite) need a C compiler for each target. The flake supplies it (0005).
- Conformance tests: use the Oils spec tests and the POSIX shell specification as references.
