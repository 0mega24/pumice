# home-manager module. It can not set the login shell: set `users.users.<name>.shell` in NixOS, or run `chsh`.
self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.pumice;
  # psh finds a plugin by the url of its lock entry, then in the plugin folder by name. The url
  # `nix/<name>` is no git remote: `psh plugin update` fails for these, and the Nix source is the version.
  lock = builtins.toJSON {
    version = 1;
    plugins = lib.mapAttrs (name: _: {
      url = "nix/${name}";
      commit = "nix";
    }) cfg.plugins;
  };
  declare = lib.concatMapStrings (name: "psh.plugin(\"nix/${name}\")\n") (lib.attrNames cfg.plugins);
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
    configLua = lib.mkOption {
      type = lib.types.lines;
      default = "";
      description = "Lines for `$XDG_CONFIG_HOME/pumice/config.lua`.";
    };
    pshrc = lib.mkOption {
      type = lib.types.lines;
      default = "";
      description = "Lines for `~/.pshrc`.";
    };
    plugins = lib.mkOption {
      type = lib.types.attrsOf (lib.types.either lib.types.path lib.types.package);
      default = { };
      description = "Plugins by name (lowercase letters, digits, `_`, `-`), each a folder or derivation with a `plugin.lua`.";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.package ];
    home.file.".pshrc" = lib.mkIf (cfg.pshrc != "") { text = cfg.pshrc; };
    xdg.configFile = {
      "pumice/config.lua" = lib.mkIf (cfg.configLua != "" || cfg.plugins != { }) {
        text = declare + cfg.configLua;
      };
      "pumice/plugins.lock" = lib.mkIf (cfg.plugins != { }) { text = lock + "\n"; };
    };
    xdg.dataFile = lib.mapAttrs' (
      name: src: lib.nameValuePair "pumice/plugins/${name}" { source = src; }
    ) cfg.plugins;
  };
}
