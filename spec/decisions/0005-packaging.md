# 0005: Packaging with Nix, crane and static musl binaries

Status: accepted, 2026-11-15

## Context

The shell must be Nix-native and must run on any Linux distro. It must build for x86_64 and aarch64.
Later C dependencies (Lua, SQLite) need a C compiler for each target.

## Decision

- `flake.nix` with inputs `nixpkgs`, `crane` and `rust-overlay`. `flake.lock` pins all versions.
- `rust-overlay` supplies the stable toolchain with the musl standard libraries prebuilt. This prevents a
  rustc build from source for each cross target.
- `pkgsCross` supplies the C cross compiler and linker for each musl target.

Outputs (on x86_64-linux and aarch64-linux hosts):

| Output | Content |
|---|---|
| `packages.psh` (default) | Native build, linked to the host libc. For NixOS and nix profile. |
| `packages.psh-static-x86_64` | Static musl binary, `x86_64-unknown-linux-musl`. Runs on any x86_64 distro. |
| `packages.psh-static-aarch64` | Static musl binary, `aarch64-unknown-linux-musl`. Runs on any aarch64 distro. |
| `devShells.default` | Toolchain, rustfmt, clippy, rust-analyzer. |
| `checks` | Build, clippy, fmt, tests. |

`psh-full` (feature `data`) comes with 0004.

Name:

- The crate and project are `pumice`. The binary is `psh`.
- The Perl Shell also uses `psh` (Debian/Ubuntu). For distro packages, ship `pumice` as the binary and `psh`
  as an optional symlink. Nix and static tarballs ship `psh`.

## Consequences

- Distro packages (deb, rpm, AUR) are a later task. They can wrap the static binaries.
- The first static build can take a long time if the cross gcc is not in the binary cache.
