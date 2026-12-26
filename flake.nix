{
  description = "pumice: a POSIX-like shell with Lua config (binary: psh)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    yash-src = {
      url = "github:magicant/yash/2.61";
      flake = false;
    };
    smoosh-src = {
      url = "github:mgree/smoosh/cc67dbe6a4953e51431997eac025b5e3f46c3d2d";
      flake = false;
    };
    # Oils has no git tags: this is the head of its branch release/0.38.0.
    oils-src = {
      url = "github:oils-for-unix/oils/a681da6c12a1f6280539e2e2a068720ace54db07";
      flake = false;
    };
    nvm-src = {
      url = "github:nvm-sh/nvm/v0.40.1";
      flake = false;
    };
    asdf-src = {
      url = "github:asdf-vm/asdf/v0.15.0";
      flake = false;
    };
    sdkman-src = {
      url = "github:sdkman/sdkman-cli/5.19.0";
      flake = false;
    };
    conda-src = {
      url = "github:conda/conda/24.11.3";
      flake = false;
    };
    bash-completion-src = {
      url = "github:scop/bash-completion/2.16.0";
      flake = false;
    };
    # Only the VM test check uses it.
    home-manager = {
      url = "github:nix-community/home-manager";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      rust-overlay,
      yash-src,
      smoosh-src,
      oils-src,
      nvm-src,
      asdf-src,
      sdkman-src,
      conda-src,
      bash-completion-src,
      home-manager,
      ...
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAll = nixpkgs.lib.genAttrs systems;

      # The man page, and the examples that `psh --init-config` also embeds.
      postInstall = "installManPage man/psh.1\nmkdir -p $out/share/pumice\ncp -r examples $out/share/pumice/";
      overlays = [ (import rust-overlay) ];

      commonArgs = pkgs: craneLib: {
        pname = "pumice";
        inherit (craneLib.crateNameFromCargoToml { cargoToml = ./Cargo.toml; }) version;
        src = pkgs.lib.cleanSourceWith {
          src = ./.;
          filter =
            path: type:
            (craneLib.filterCargoSources path type)
            || (pkgs.lib.hasInfix "/tests/posix/" path)
            || (pkgs.lib.hasInfix "/tests/l2/" path)
            || (pkgs.lib.hasInfix "/tests/l3/" path)
            || (pkgs.lib.hasInfix "/tests/compat/" path)
            || (pkgs.lib.hasSuffix "/man" path || pkgs.lib.hasInfix "/man/" path)
            || (pkgs.lib.hasSuffix "/examples" path || pkgs.lib.hasInfix "/examples/" path)
            # A test loads the Lua sample of the README, so it stays valid.
            || (path == toString ./README.md)
            # A test loads the Lua reference of the book.
            || (pkgs.lib.hasSuffix "/docs" path || pkgs.lib.hasInfix "/docs/book" path)
            || (pkgs.lib.hasSuffix ".lua" path);
          name = "source";
        };
        strictDeps = true;
      };

      perSystem =
        system:
        let
          pkgs = import nixpkgs { inherit system overlays; };
          # What the builds and the CI lanes need. rust-docs alone would double the size of the CI shell.
          toolchain = pkgs.rust-bin.stable.latest.minimal.override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
          };
          devToolchain = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
          };
          craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
          args = commonArgs pkgs craneLib;
          cargoArtifacts = craneLib.buildDepsOnly args;

          referenceShells = [
            pkgs.dash
            pkgs.yash
          ];
          corpus = {
            PUMICE_YASH_TESTS = "${yash-src}/tests";
            PUMICE_SMOOSH_TESTS = "${smoosh-src}/tests";
            PUMICE_OILS_TESTS = "${oils-src}/spec";
            PUMICE_NVM = "${nvm-src}";
            PUMICE_ASDF = "${asdf-src}";
            PUMICE_SDKMAN = "${sdkman-src}";
            PUMICE_CONDA = "${conda-src}";
            PUMICE_BASH_COMPLETION = "${bash-completion-src}";
          };

          # pkgsCross supplies the C compiler and linker for the musl target.
          static =
            crossConfig: cargoExtraArgs:
            let
              crossPkgs = import nixpkgs {
                localSystem = system;
                crossSystem = {
                  config = crossConfig;
                  isStatic = true;
                };
                inherit overlays;
              };
              crossCrane = (crane.mkLib crossPkgs).overrideToolchain (
                p:
                p.rust-bin.stable.latest.default.override {
                  targets = [ p.stdenv.hostPlatform.rust.rustcTarget ];
                }
              );
            in
            crossPkgs.callPackage (
              _:
              crossCrane.buildPackage (
                (commonArgs crossPkgs crossCrane)
                // {
                  inherit cargoExtraArgs;
                  doCheck = false;
                  nativeBuildInputs = [ crossPkgs.buildPackages.installShellFiles ];
                  inherit postInstall;
                  # NixOS takes a login shell (`users.users.<name>.shell`) only with shellPath.
                  passthru.shellPath = "/bin/psh";
                  meta.mainProgram = "psh";
                }
              )
            ) { };

          mkPsh =
            extra:
            craneLib.buildPackage (
              args
              // {
                nativeBuildInputs = [ pkgs.installShellFiles ];
                inherit postInstall;
                # `checks.test` and `make check` run the tests; the package build does not repeat them.
                doCheck = false;
                # NixOS takes a login shell (`users.users.<name>.shell`) only with shellPath.
                passthru.shellPath = "/bin/psh";
                meta.mainProgram = "psh";
              }
              // extra
            );
          psh = mkPsh { inherit cargoArtifacts; };
          fullArgs = args // {
            cargoExtraArgs = "--locked --features psh/data";
          };
          psh-full = mkPsh {
            inherit (fullArgs) cargoExtraArgs;
            cargoArtifacts = craneLib.buildDepsOnly fullArgs;
          };
          # All that the make targets of the CI lanes run.
          ciShellArgs = corpus // {
            # Dev shells only: nix package builds stay hermetic and do not use the cache.
            RUSTC_WRAPPER = "sccache";
            packages =
              referenceShells
              ++ (with pkgs; [
                actionlint
                cargo-deny
                cargo-machete
                cargo-mutants
                cargo-nextest
                deadnix
                gnumake
                nixfmt
                sccache
                statix
                typos
                zizmor
                zsh
              ]);
          };
          mkDevShell =
            extraPackages: extraEnv:
            (craneLib.overrideToolchain devToolchain).devShell (
              ciShellArgs
              // extraEnv
              // {
                packages =
                  ciShellArgs.packages
                  ++ extraPackages
                  ++ (with pkgs; [
                    hyperfine
                    nfpm
                    nodejs
                  ]);
              }
            );
        in
        {
          inherit pkgs psh;
          packages = {
            default = psh;
            inherit psh psh-full;
            psh-static-x86_64 = static "x86_64-unknown-linux-musl" "--locked";
            psh-static-x86_64-full = static "x86_64-unknown-linux-musl" fullArgs.cargoExtraArgs;
            psh-static-aarch64 = static "aarch64-unknown-linux-musl" "--locked";
            psh-static-aarch64-full = static "aarch64-unknown-linux-musl" fullArgs.cargoExtraArgs;
            # The docs site (Starlight): `make book` builds it to target/book, for a static web server.
            docs = import ./site { inherit pkgs; };
          };
          checks = {
            inherit psh;
            clippy = craneLib.cargoClippy (
              args
              // {
                inherit cargoArtifacts;
                cargoClippyExtraArgs = "--all-targets -- -D warnings";
              }
            );
            fmt = craneLib.cargoFmt { inherit (args) src; };
            test = craneLib.cargoTest (
              args
              // {
                inherit cargoArtifacts;
                nativeCheckInputs = referenceShells;
                inherit (corpus)
                  PUMICE_YASH_TESTS
                  PUMICE_SMOOSH_TESTS
                  PUMICE_OILS_TESTS
                  PUMICE_NVM
                  PUMICE_ASDF
                  PUMICE_SDKMAN
                  PUMICE_CONDA
                  PUMICE_BASH_COMPLETION
                  ;
              }
            );
          };
          ciShell = craneLib.devShell ciShellArgs;
          devShell = mkDevShell [ ] { };
          # The default shell plus the shells and tools that `make bench` compares against.
          benchShell =
            mkDevShell
              (with pkgs; [
                fish
                fzf
                jq
                python3
                starship
                zoxide
              ])
              {
                BENCH_ZSH_AUTOSUGGEST = "${pkgs.zsh-autosuggestions}/share/zsh-autosuggestions";
                BENCH_ZSH_HIGHLIGHT = "${pkgs.zsh-syntax-highlighting}/share/zsh-syntax-highlighting";
              };
        };

      all = forAll perSystem;
    in
    {
      packages = forAll (s: all.${s}.packages);
      homeManagerModules.default = import ./nix/hm-module.nix self;
      nixosModules.default = import ./nix/nixos-module.nix self;
      checks = forAll (
        s:
        all.${s}.checks
        // nixpkgs.lib.optionalAttrs (s == "x86_64-linux") {
          vm = import ./nix/vm-test.nix {
            inherit self home-manager;
            inherit (all.${s}) pkgs;
          };
        }
      );
      devShells = forAll (s: {
        default = all.${s}.devShell;
        ci = all.${s}.ciShell;
        bench = all.${s}.benchShell;
      });
      formatter = forAll (s: all.${s}.pkgs.nixfmt);
    };
}
