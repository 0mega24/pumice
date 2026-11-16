{
  description = "pumice: a POSIX-like shell with Lua config (binary: psh)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      crane,
      rust-overlay,
      ...
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAll = nixpkgs.lib.genAttrs systems;
      overlays = [ (import rust-overlay) ];

      commonArgs = craneLib: {
        pname = "pumice";
        inherit (craneLib.crateNameFromCargoToml { cargoToml = ./Cargo.toml; }) version;
        src = craneLib.cleanCargoSource ./.;
        strictDeps = true;
      };

      perSystem =
        system:
        let
          pkgs = import nixpkgs { inherit system overlays; };
          toolchain = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
          };
          craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
          args = commonArgs craneLib;
          cargoArtifacts = craneLib.buildDepsOnly args;

          # pkgsCross supplies the C compiler and linker for the musl target.
          static =
            crossConfig:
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
              { }:
              crossCrane.buildPackage (
                (commonArgs crossCrane)
                // {
                  doCheck = false;
                  meta.mainProgram = "psh";
                }
              )
            ) { };

          psh = craneLib.buildPackage (
            args
            // {
              inherit cargoArtifacts;
              meta.mainProgram = "psh";
            }
          );
        in
        {
          inherit pkgs psh;
          packages = {
            default = psh;
            inherit psh;
            psh-static-x86_64 = static "x86_64-unknown-linux-musl";
            psh-static-aarch64 = static "aarch64-unknown-linux-musl";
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
            fmt = craneLib.cargoFmt { src = args.src; };
            test = craneLib.cargoTest (args // { inherit cargoArtifacts; });
          };
          devShell = craneLib.devShell {
            checks = { inherit psh; };
            packages = with pkgs; [
              cargo-deny
              cargo-machete
              cargo-mutants
              cargo-nextest
              gnumake
              typos
            ];
          };
        };

      all = forAll perSystem;
    in
    {
      packages = forAll (s: all.${s}.packages);
      checks = forAll (s: all.${s}.checks);
      devShells = forAll (s: { default = all.${s}.devShell; });
      formatter = forAll (s: all.${s}.pkgs.nixfmt-rfc-style);
    };
}
