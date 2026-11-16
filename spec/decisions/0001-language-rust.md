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

Use Rust, edition 2024. The project is `pumice` and the binary is `psh`. The code is a workspace (0006).

Planned crates (each needs its own record when it is added):

| Part | Crate | Note |
|---|---|---|
| Parser | none (hand-written, crate `psh-syntax`) | Shell lexing depends on context. Use `brush` as a reference only. |
| Line editor | none (own, crate `psh-editor`) | Needs kitty keyboard protocol, OSC 133, async segments (0009). |
| Lua | `mlua`, feature `lua54` + `vendored` | No system Lua. |
| Syscalls | `nix` | fork, exec, setpgid, tcsetpgrp, signals. |
| Arguments | `lexopt` | POSIX flags such as `-e` and `+e`. |
| Errors | `thiserror` | |
| SQL (feature `data` only) | `rusqlite`, feature `bundled` | See 0004. History does not use SQL (0011). |

## Consequences

- C dependencies (Lua, SQLite) need a C compiler for each target. The flake supplies it (0005).
- Conformance tests: see 0008.
