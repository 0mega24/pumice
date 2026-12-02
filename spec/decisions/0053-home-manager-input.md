# 0053: home-manager as a flake input for the module test

Status: accepted, 2026-12-02.

## Context

0018 asks for a home-manager module and a NixOS module, both named `programs.pumice`. The test of the home-manager module
needs home-manager itself, as a NixOS module in a VM test.

## Decision

- Flake input (approved by the user on 2026-12-02): `home-manager` from `github:nix-community/home-manager`, with
  `inputs.nixpkgs.follows = "nixpkgs"`.
- Only `checks.x86_64-linux.vm` uses it. No package uses it. The modules need no input: they take `lib`, `pkgs` and `config`
  from the module system.
- The lock changes only through `nix flake update home-manager`.

## Why

- The VM test shows that a user logs in with psh, with a config from home-manager. A mock of home-manager would not
  prove that.
- An input that only a check uses does not change the packages, the static builds or the minimal build.
