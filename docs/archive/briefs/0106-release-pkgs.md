# 0106: release tarballs, deb, rpm and AUR (M7 P2)

bd: psh-68c.1 (rest: tarballs, AUR, deb, rpm)

## Goal

0018 lists the release artifacts. P1 made the static builds and the man page. P2 makes one command, `make release`, that
puts every artifact in `dist/`, and the AUR recipes. Upload stays by hand (`gh release`, the AUR push): no CI change.

## Design

1. **What ships.** The packages ship the `-full` static build (`|>` and `sql`): the README shows it, and it is the
   daily driver. One build per arch, `x86_64` and `aarch64`. The default completions are inside the binary
   (`lua.rs` `include_str!`), so no completion files ship.
2. **`make release`** (a new target in the Makefile group "Build"; `VERSION` from `Cargo.toml`):
   - `nix build .#psh-static-x86_64-full .#psh-static-aarch64-full`;
   - `dist/pumice-<version>-<arch>-linux-musl.tar.gz`, each with a top folder `pumice-<version>-<arch>/` that holds
     `psh`, `psh.1.gz`, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`;
   - deb and rpm for `amd64`/`x86_64` and `arm64`/`aarch64` with `nfpm` from one `packaging/nfpm.yaml` (arch and version
     from the environment);
   - `dist/SHA256SUMS` for all files.
   Add `/dist` to `.gitignore`. Add `nfpm` to the dev shell packages in `flake.nix` (from nixpkgs; no flake input).
3. **deb and rpm content** (0005, 0018): `/usr/bin/pumice` (the binary), `/usr/bin/psh` a symlink to it (the Perl Shell
   also uses `psh`), `/usr/share/man/man1/psh.1.gz` and `pumice.1.gz` a symlink, the licenses in
   `/usr/share/licenses/pumice/` (rpm `%license`) and `/usr/share/doc/pumice/` (deb). Package name `pumice`, license
   `MIT OR Apache-2.0`, homepage from `Cargo.toml`. No post-install script: adding psh to `/etc/shells` stays the user's
   choice (the man page FILES and the README install part can say how).
4. **AUR** in `packaging/aur/`: `pumice-bin/PKGBUILD` (source: the release tarball URL on GitHub, `x86_64` and
   `aarch64`) and `pumice/PKGBUILD` (source build: `cargo build --release --locked --features data`, `makedepends=(cargo)`),
   each with `.SRCINFO` made by `makepkg --printsrcinfo`. Both install as in point 3. Checksums: `make release` prints the
   sums; the PKGBUILD of `pumice-bin` takes them from `dist/SHA256SUMS` when you write it for this version.
5. **Proof** (in the PR, not a Rust test): on dev-02, in containers (`docker run --rm`, images `debian:stable`,
   `fedora:latest`, `archlinux:latest`):
   - install the amd64 deb with `apt-get install ./pumice_*.deb`, then `psh -c 'echo ok'`, `pumice --version`,
     `man -w psh` (install `man-db` first if needed), `printf '[{"a":1}]' | psh -c 'cat |> from json |> to csv'`;
   - the same with the x86_64 rpm and `dnf install`;
   - `makepkg` of `pumice-bin` from the local tarball (as a non-root user in the container; point `source` at the file
     for this test only, not in the committed PKGBUILD), then the same three commands;
   - `tar tzf` of each tarball, `dpkg-deb -c` and `rpm -qlp` listings.
   Fill the Proof cells of the M7 rows "Release tarballs, AUR, deb, rpm" in `docs/v1-checklist.md`.

Not in P2 (YAGNI): a minimal (no `data`) package, a CI release job, signing, a Debian source package, a Homebrew or
other recipe, upload scripts, an `/etc/shells` post-install step.

Budget: about 120 lines in total (Makefile about 25, nfpm.yaml about 40, the two PKGBUILDs about 60). No Rust change.

## Your role: one worker on dev-02

One worker, in the `tdm` space `release-pkgs` on dev-02, branch `release-pkgs`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-release-pkgs.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Scratch cleanup: quote paths (`rm -f -- "${d:?}"/x`), so no permission prompt stops you.

## Constraints

- No Rust change, no new crate, no flake input. `flake.lock` and `Cargo.lock` do not change.
- The Makefile: only the new `release` target (with its `make help` line). `flake.nix`: only `nfpm` in the dev shell.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, `.config/` or `.github/`.
- Never print the environment or a secret. Never use `sudo` on the host (root inside a container is fine). Never use
  `pkill -f`. Scratch folders through `mktemp -d`. Remove the containers you start (`--rm`).
- Upload nothing: no `gh release`, no AUR push.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- `make release` on dev-02 makes 2 tarballs, 2 debs, 2 rpms and `SHA256SUMS` in `dist/`.
- The container proofs of point 5 pass; the report quotes their output.
- `make quick` and `nix flake check` pass (no Rust change, so no `make check`), and the branch is pushed.
- The report gives the lines per file and the size of each artifact.
