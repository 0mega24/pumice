# 0049: the embedded Lua of the start is bytecode

Status: accepted, 2026-12-01.

## Context

The first prompt with a config took 5.06 ms on dev-02, against a baseline of 4.09 and a bench limit of 5.11. The Lua
parser is about half of the user instructions to the first prompt.

Measured on 794cb18, release build, dev-02: callgrind of psh, one dump for each call of `luaY_parser`, with the reference
configs of the bench. Thousands of instructions:

| Chunk | psh config | starship | heavy |
|---|---:|---:|---:|
| prelude | 1,331 | 1,331 | 1,336 |
| `plugin.lua` | 235 | 235 | 235 |
| `loader.lua` | - | 758 | 757 |
| integrations | - | 138 | 583 |
| the plugins of the user | - | - | 253 |
| `config.lua` | 93 | 11 | 1,832 |
| parser, all | 1,657 | 2,472 | 4,993 |
| psh, all | 3,779 | 4,908 | 10,228 |

The goal is 30 % fewer user instructions to the first prompt.

## Options

**Load less at start** (compile parts of the embedded chunks at their first use) does not reach the goal. With the psh
config it needs 1,130k fewer, which is 72 % of all that is parsed of the prelude and `plugin.lua`. With starship it needs
1,470k. What a prompt does not use is about `psh.async`, the run of hooks, and the lazy and completion parts of
`loader.lua`: by their lines, at most 700k, and less in a shell that has a startup or prompt hook. It also adds a stub for
each part.

**Bytecode at build time** removes the parse of all embedded chunks of the start: up to 1,566k with the psh config and
2,462k with starship, less the cost to load the bytes.

A cache of bytecode on disk is not an option: it is a file that psh must trust and keep fresh.

## Decision

- `crates/psh/build.rs` compiles the prelude (moved to `src/prelude.lua`), `plugin.lua`, `loader.lua` and the
  integrations with the Lua of mlua, and psh holds the bytes.
- The debug information stays: it has the chunk names and the lines of errors, and the names in their messages. The chunk
  names are set in `build.rs`.
- `complete.lua` and the completion specs stay text: no start loads them.
- The loader loads an integration with mode `b`. A plugin and its manifest stay mode `t`.
- `load` in user code is as before. It is the one of Lua, which takes text and binary chunks.

## Changes in the build

- `mlua` is a build dependency too, with the same version and features. So Lua compiles a second time, for the build
  machine. A cross build needs a C compiler for the build machine.
- The bytecode of the build machine loads on the target. Lua checks the byte order and the sizes of the instruction and
  number types at each load, and they are the same on x86_64 and aarch64. A target where they differ fails at the start of
  an interactive shell, so a new target needs this check.

## Consequences

- A syntax error in an embedded chunk of the start fails the build.
- The user's `config.lua` and plugins are parsed at each start as before.
