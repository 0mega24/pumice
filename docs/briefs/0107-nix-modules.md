# 0107: home-manager and NixOS modules (M7 P3)

bd: psh-68c.2

## Goal

0018 asks for two modules named `programs.pumice`: one for home-manager (the user's config) and one for NixOS (the
system: `/etc/shells` and restricted profiles). A NixOS VM test proves both: a user logs in with psh as the login shell,
with a config from home-manager, and a restricted profile works. The user approved home-manager as a flake input for
this test (2026-12-02).

## Design

1. **Decision record first.** `spec/decisions/0053-home-manager-input.md` (copy the form of 0050): home-manager is a flake
   input (`inputs.nixpkgs.follows = "nixpkgs"`) used only by the VM test check, not by any package; the modules
   themselves need no input. Commit it alone, before the code. Add the input with `nix flake lock --update-input`
   (or `nix flake update home-manager`); quote the command in the report. `flake.lock` changes only through it.
2. **Files.** `nix/hm-module.nix`, `nix/nixos-module.nix`, `nix/vm-test.nix`. Flake outputs:
   `homeManagerModules.default`, `nixosModules.default` (system-independent, outside `perSystem`), and
   `checks.<system>.vm` for `x86_64-linux` only. Each module's `package` option defaults to this flake's `psh-full` for
   the host system.
3. **home-manager `programs.pumice`:** `enable`; `package`; `configLua` (lines, written to
   `$XDG_CONFIG_HOME/pumice/config.lua`); `pshrc` (lines, to `~/.pshrc`); `plugins` (an attribute set from a name to a
   source path or derivation, for example from `fetchFromGitHub`). Read `crates/psh/src/builtin/plugin.rs` and 0015 for
   where psh finds plugins and what `plugins.lock` holds (JSON, `version` 1), and make the module put each plugin where
   psh finds it and write the lock that psh reads, so no `psh plugin add` and no network is needed. Adds the package to
   `home.packages`. home-manager can not set the login shell: the option docs say to set `users.users.<name>.shell` in
   NixOS (or `chsh` elsewhere).
4. **NixOS `programs.pumice`:** `enable`; `package` (adds it to `environment.systemPackages` and its `bin/psh` to
   `environment.shells`); `restricted.profiles` (an attribute set from a profile name to a TOML attribute set, written
   to `/etc/pumice/restricted.d/<name>.toml` with `pkgs.formats.toml`; owned by root, mode 0644, as 0013 requires).
   Read spec/decisions/0013 and the policy code for the profile format; do not invent keys.
5. **VM test** (`pkgs.testers.runNixOSTest`, one machine): user `alice` with `shell = <psh>`, home-manager as a NixOS
   module with `programs.pumice` (a `configLua` that sets a prompt or a variable, a `pshrc` that sets an alias, one plugin
   from a local test folder); one restricted profile `ops` that allows `cat` and refuses `ls`. The test script checks:
   - `su - alice -c 'echo $0; alias'`: psh ran as the login shell and the alias from `pshrc` is set;
   - `grep psh /etc/shells`;
   - the plugin is listed (`psh plugin list` or its command runs);
   - `psh --profile ops -c 'cat /etc/hostname'` works and `psh --profile ops -c ls` is refused.
   Use the minimal `psh` package in the test if `psh-full` makes it slow; say which in the report.
6. **Checklist:** fill the Proof cell of the M7 row "home-manager and NixOS modules" with `nix build .#checks.x86_64-linux.vm`.

Not in P3 (YAGNI): a darwin module, a module option for every psh option, a NixOS option for user configs (home-manager
does that), restricted profile validation in Nix (psh validates at start), a `programs.pumice.enableAsLoginShell` that
edits other users.

Budget: about 200 lines of Nix in total. No Rust change.

## Your role: one worker on dev-02

One worker, in the `tdm` space `nix-modules` on dev-02, branch `nix-modules`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-nix-modules.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not with shell heredocs, and quote paths in `rm`
(`rm -f -- "${d:?}"/x`), so no permission prompt stops you.

## Constraints

- No Rust change, no crate. The only new flake input is home-manager, through `nix flake`, never by hand.
- `flake.nix`: the input, the module outputs and the check; nothing else.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Never print the environment or a secret. Never use `sudo` on the host. Never use `pkill -f`. Scratch folders through
  `mktemp -d`.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- `nix build .#checks.x86_64-linux.vm` passes on dev-02 (KVM); the report quotes the test log lines of each check.
- `nix flake check --no-build` evaluates; `make quick` passes; the branch is pushed.
- The report gives the `nix flake` command for the input, the locked home-manager revision, and the lines per file.
