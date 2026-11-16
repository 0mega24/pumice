# 0018: Packaging and CI

Status: accepted, 2026-11-15. Adds to 0005.

## Decision

| Output | Content |
|---|---|
| `packages.psh`, `packages.psh-full` | Native builds; `-full` has the `data` feature. |
| `packages.psh-static-{x86_64,aarch64}` and `-full` variants | Static musl binaries. |
| Release tarballs | `pumice-<version>-<arch>-linux-musl.tar.gz`: `psh`, licenses, man page, default completions. |
| AUR | `pumice-bin` (from the tarball) and `pumice` (from source). |
| deb and rpm | Built from the static binaries with `nfpm`. |
| home-manager module | `programs.pumice`: enable, `configLua`, `pshrc`, plugins from the lock file, set as login shell. |
| NixOS module | `programs.pumice`: adds psh to `/etc/shells`; `restricted.profiles` writes `/etc/pumice/restricted.d`. |

- Distro packages install the binary as `pumice` and a `psh` symlink, because the Perl Shell also uses `psh`
  (0005).
- CI: none for now. `make check` runs locally before each merge. `make release` builds all release artifacts
  locally; upload is by hand with `gh release`.
