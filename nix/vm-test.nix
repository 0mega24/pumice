# One VM: alice logs in with psh and a home-manager config, and a restricted profile works.
{
  pkgs,
  self,
  home-manager,
}:
let
  psh = self.packages.${pkgs.stdenv.hostPlatform.system}.psh;
  demo = pkgs.writeTextDir "plugin.lua" "return { name = 'demo' }";
in
pkgs.testers.runNixOSTest {
  name = "pumice";
  nodes.machine = {
    imports = [
      self.nixosModules.default
      home-manager.nixosModules.home-manager
    ];
    programs.pumice = {
      enable = true;
      package = psh;
      restricted.profiles.ops = {
        commands = [
          {
            path = "${pkgs.gnugrep}/bin/grep";
            args = [ "*" ];
          }
        ];
        env.set.PATH = "${pkgs.gnugrep}/bin";
        paths.read = [
          "/etc/hostname"
          "/nix/store"
        ];
        layers = {
          landlock = "off";
          seccomp = "off";
          net = true;
          tmp = "shared";
        };
      };
    };
    users.users.alice = {
      isNormalUser = true;
      shell = "${psh}/bin/psh";
    };
    home-manager.users.alice = {
      imports = [ self.homeManagerModules.default ];
      home.stateVersion = "25.05";
      home.enableNixpkgsReleaseCheck = false;
      programs.pumice = {
        enable = true;
        package = psh;
        configLua = "psh.var.GREETING = 'hello'";
        pshrc = "alias hi='echo hi'";
        plugins.demo = demo;
      };
    };
  };
  testScript = ''
    machine.wait_for_unit("multi-user.target")
    machine.succeed("grep psh /etc/shells")
    out = machine.succeed("su - alice -c 'echo $0; alias'")
    assert "psh" in out and "hi=" in out, out
    # Interactive, so psh reads config.lua; only configLua sets GREETING.
    assert "hello" in machine.succeed("su - alice -c \"${psh}/bin/psh -i -c 'echo \\$GREETING'\"")
    assert "demo" in machine.succeed("su - alice -c 'plugin list'")
    assert machine.succeed("${psh}/bin/psh --profile ops -c 'grep machine /etc/hostname'").strip() == "machine"
    machine.fail("${psh}/bin/psh --profile ops -c ls")
  '';
}
