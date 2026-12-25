# The docs site: the pages in docs/book/src (the command reference there is written by `make docs`),
# with the banner and the demo pictures they link to.
{ pkgs }:
let
  inherit (pkgs) lib;
in
pkgs.buildNpmPackage {
  pname = "pumice-docs";
  inherit ((lib.importTOML ../Cargo.toml).workspace.package) version;
  src = lib.fileset.toSource {
    root = ./..;
    fileset = lib.fileset.unions [
      ../docs/book/src
      ../docs/assets
      (lib.fileset.fileFilter (f: f.hasExt "gif") ../docs/demo)
      (lib.fileset.difference ./. (
        lib.fileset.unions [
          (lib.fileset.maybeMissing ./node_modules)
          (lib.fileset.maybeMissing ./dist)
          (lib.fileset.maybeMissing ./.astro)
          (lib.fileset.maybeMissing ./src/content/docs)
          ./default.nix
        ]
      ))
    ];
  };
  sourceRoot = "source/site";
  npmDepsHash = "sha256-tR8Sh3IV2/7A7BOYYf4z7WpryG1f/hekqjD4EGGUa6g=";
  env.ASTRO_TELEMETRY_DISABLED = "1";
  preBuild = "node sync.mjs";
  installPhase = "cp -r dist $out";
}
