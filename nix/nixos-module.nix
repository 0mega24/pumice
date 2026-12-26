# NixOS module: psh in `/etc/shells` and restricted profiles in `/etc/pumice/restricted.d`.
self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.pumice;
  toml = pkgs.formats.toml { };
in
{
  options.programs.pumice = {
    enable = lib.mkEnableOption "pumice, a POSIX shell with Lua config";
    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.psh-full;
      defaultText = lib.literalExpression "pumice.packages.\${system}.psh-full";
      description = "The psh package.";
    };
    restricted.profiles = lib.mkOption {
      type = lib.types.attrsOf toml.type;
      default = { };
      example = lib.literalExpression ''{ backup = { match.user = [ "backup" ]; commands = [ { path = "/run/current-system/sw/bin/rsync"; args = [ "*" ]; } ]; paths = { read = [ "/srv/backup" "/nix/store" ]; write = [ "/srv/backup" ]; }; }; }'';
      description = ''
        Restricted profiles by name. Each is the body of `[profile.<name>]` in a policy file.
        `paths.read` and `paths.write` give no right to execute. A program that starts others, as many
        wrappers of nixpkgs do, needs them in `paths.exec`; `[ "/nix/store" ]` permits each program of
        the store as a helper.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    environment = {
      systemPackages = [ cfg.package ];
      shells = [ "${cfg.package}/bin/psh" ];
      # psh refuses a link and a file that root does not own, so the files are copies with a mode.
      etc = lib.mapAttrs' (
        name: profile:
        lib.nameValuePair "pumice/restricted.d/${name}.toml" {
          source = toml.generate "${name}.toml" { profile.${name} = profile; };
          mode = "0644";
          uid = 0;
          gid = 0;
        }
      ) cfg.restricted.profiles;
    };
  };
}
