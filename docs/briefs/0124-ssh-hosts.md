# 0124: ssh completes the hosts of known_hosts and of history (psh-68c.20)

## Goal

The user's zsh history has ssh to 51 targets, mostly `user@192.168.x.x` with no `~/.ssh/config` entry. psh's own ssh
spec (`crates/psh/completions/ssh.lua`) gives only the `Host` names of `~/.ssh/config`, and as a spec of psh it comes
before carapace, so `ssh 192.168.1.1<Tab>` gives nothing, where carapace alone gives the 73 hosts of
`~/.ssh/known_hosts`. Make psh's spec give these hosts too.

## Design

1. `hosts(words)` in `ssh.lua` also reads `~/.ssh/known_hosts` (and `UserKnownHostsFile` is out of scope): the first
   field of each line is a list of names split by `,`. A name `[host]:port` gives `host`. A hashed line (`|1|...`),
   a marker line (`@cert-authority`, `@revoked`) and a comment give nothing.
2. It also gives the targets of past ssh commands: `psh.history.search("ssh ", N)` (an existing API; pick N = 500 or
   the API's limit), the first word after `ssh` that is not an option or the argument of an option that takes one
   (`-p 22`, `-i key`, `-l user`, `-J host`, `-o opt`, ...: use the `flags` table of the spec, where `arg` is set). A
   target `user@host` is given as it is (so `ssh root@192<Tab>` works), and `host` alone too.
3. No duplicates; the order: config hosts, then history targets (most recent first), then known_hosts.
4. `-J` uses the same list (it already calls `hosts`).
5. Docs: none needed beyond a line in docs/progress.md (the orchestrator writes that); if the book lists what the
   ssh spec completes, update that line.

Not in this slice: pkill, kill or killall (carapace covers them for the user; built-in specs belong to psh-64x),
`scp` or `rsync`, `UserKnownHostsFile`, `Include` in the config.

Budget: about 40 lines of Lua; tests as rows.

## Tests (red first)

Use the existing completion tests of the specs (search `ssh` in `crates/psh/tests/`), with a fake HOME:

- `known_hosts` with `a.example,10.0.0.1 ssh-ed25519 AAAA`, `[b.example]:2222 ssh-rsa AAAA`, `|1|abc= ssh-rsa AAAA`,
  `@revoked c.example ssh-rsa AAAA` and `# comment`: `ssh <Tab>` gives `a.example`, `10.0.0.1`, `b.example`, and not
  the hashed, revoked or comment lines.
- History with `ssh -p 2222 root@10.0.0.9` and `ssh dev`: the list has `root@10.0.0.9` and `dev`, not `2222`.
- With no `~/.ssh` folder and no history, no error and no host.

## Your role: one worker on dev-01

One worker, in the `tdm` space `ssh-hosts` on dev-01, branch `ssh-hosts`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-ssh-hosts.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Before you write a function,
search for one that does the job (`rg`), also in the other specs and integrations.

## Constraints

- No Rust change unless a test helper needs one. No new crate, no flake input, no CI change.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test; ask
  the user in this terminal before you change an existing one, with the test name.
- Never read the real `~/.ssh` of the machine in a test: a fake HOME only.
- Before you report: `make quick`, `cargo nextest run -p psh`, `cargo clippy --workspace --all-targets -- -D
  warnings`, and `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives net Lua and test lines and the red and green output.
