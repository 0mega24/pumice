# Install

pumice runs on Linux only (x86_64, aarch64). Take a release asset (Packages below) or build it. Every path below gives the same `psh` binary. The `-full`
build adds the `|>` data pipeline and SQL; the plain build has neither.

## Nix

With flakes:

```sh
nix run github:0mega24/pumice#psh-full               # with |> and SQL
nix build github:0mega24/pumice                      # ./result/bin/psh, without data
nix build github:0mega24/pumice#psh-static-x86_64    # static, any x86_64 Linux
```

## home-manager and NixOS

The flake has `homeManagerModules.default` and `nixosModules.default`. In home-manager the config files are options:

```nix
programs.pumice = {
  enable = true;
  configLua = ''psh.editor { mode = "vi" }'';
  pshrc = "alias ll='ls -l'";
  plugins.mine = ./plugins/mine;       # a folder with a plugin.lua
};
```

On NixOS the module puts `psh` in `/etc/shells` and writes the root-owned profiles of restricted mode:

```nix
programs.pumice = {
  enable = true;
  restricted.profiles.backup = {
    match.user = [ "backup" ];
    commands = [ { path = "/run/current-system/sw/bin/rsync"; args = [ "*" ]; } ];
  };
};
users.users.me.shell = config.programs.pumice.package;
```

## Cargo

You need Rust 1.98 or newer.

```sh
git clone https://github.com/0mega24/pumice && cd pumice
cargo build --release -p psh --features data    # ./target/release/psh
```

Leave out `--features data` for the minimal build.

## Packages

Each [GitHub release](https://github.com/0mega24/pumice/releases) has static tarballs, deb and rpm for x86_64 and
aarch64, and `SHA256SUMS`. The AUR recipes (`pumice-bin` and `pumice`) are in `packaging/aur/`. Distro packages install the binary as `pumice` with a `psh` link, because the Perl Shell already uses
the name `psh`.

## Make it your login shell

Add the full path of `psh` to `/etc/shells`, then change your shell:

```sh
echo /path/to/psh | sudo tee -a /etc/shells
chsh -s /path/to/psh
```

A shell whose name starts with `-` is a login shell, which is how `login` starts it. A login shell reads
`~/.profile` first. Keep your `PATH` and the rest of your login environment there, in plain POSIX.

## A first config

Run `psh` once. With no config, it prints one hint line before the first prompt:

```text
psh: no config yet; psh --init-config writes a commented starter
```

Then write the starter files:

```sh
$ psh --init-config
wrote /home/you/.config/pumice/config.lua
wrote /home/you/.pshrc
$ psh --init-config
kept /home/you/.config/pumice/config.lua
kept /home/you/.pshrc
```

It never overwrites a file, so you can run it again safely. [Getting started](getting-started.md) walks through
both files. More examples (integrations, a restricted profile, a plugin) are in `share/pumice/examples/` of the
package, or in `examples/` of the source.
