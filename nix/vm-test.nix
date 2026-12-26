# One VM: alice logs in with psh and a home-manager config, and the restricted profiles work.
{
  pkgs,
  self,
  home-manager,
}:
let
  psh = self.packages.${pkgs.stdenv.hostPlatform.system}.psh;
  # The profiles that the book gives for NixOS, as it gives them.
  chapter = builtins.readFile ../docs/book/src/restricted.md;
  book = pkgs.lib.head (
    pkgs.lib.splitString "```" (pkgs.lib.last (pkgs.lib.splitString "```nix\n" chapter))
  );
  # Each list has a link of root, and each layer its default.
  links = {
    commands = [
      {
        path = "/run/current-system/sw/bin/env";
        args = [ "*" ];
      }
    ];
    paths = {
      read = [
        "/nix/store"
        "/srv/in"
      ];
      write = [ "/srv/out" ];
      exec = [ "/bin/sh" ];
    };
  };
  copy = pkgs.writeText "copy" "read -r x </srv/in/file; echo \"$x\" >/srv/out/file";
  # `/late` is an automount. A private `/tmp` hides its mount, which stops no other program.
  late = {
    commands = map (path: { inherit path; }) [
      "/late/bin/hello"
      "${pkgs.coreutils}/bin/true"
    ];
    paths.read = [ "/nix/store" ];
  };
  demo = pkgs.writeTextDir "plugin.lua" "return { name = 'demo' }";
in
pkgs.testers.runNixOSTest {
  name = "pumice";
  nodes.machine = {
    imports = [
      self.nixosModules.default
      (import (builtins.toFile "book.nix" "{ ${book} }"))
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
    programs.pumice.restricted.profiles = {
      inherit links late;
      shared = late // {
        layers.tmp = "shared";
      };
      mine = links // {
        paths = links.paths // {
          exec = [ "/home/dev/sh" ];
        };
      };
    };
    systemd.tmpfiles.rules = [
      "L+ /srv/in - - - - /home/dev"
      "L+ /srv/out - - - - /home/dev/src"
    ];
    users.users.dev.isNormalUser = true;
    environment.systemPackages = [
      pkgs.git
      pkgs.rsync
    ];
    services.openssh.enable = true;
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
    import shlex

    machine.wait_for_unit("multi-user.target")
    machine.succeed("grep psh /etc/shells")
    out = machine.succeed("su - alice -c 'echo $0; alias'")
    assert "psh" in out and "hi=" in out, out
    # Interactive, so psh reads config.lua; only configLua sets GREETING.
    assert "hello" in machine.succeed("su - alice -c \"${psh}/bin/psh -i -c 'echo \\$GREETING'\"")
    assert "demo" in machine.succeed("su - alice -c 'plugin list'")
    assert machine.succeed("${psh}/bin/psh --profile ops -c 'grep machine /etc/hostname'").strip() == "machine"
    machine.fail("${psh}/bin/psh --profile ops -c ls")

    for profile, command in [("late", "${pkgs.coreutils}/bin/true"), ("shared", "/late/bin/hello")]:
        machine.succeed("systemd-mount -A -t none -o bind ${pkgs.hello} /late")
        machine.fail("findmnt -t noautofs /late")
        machine.succeed(f"${psh}/bin/psh --profile {profile} -c {command}")
        machine.succeed("systemd-umount /late")

    machine.wait_for_unit("sshd.service")
    def dev(command):
        return f"su - dev -c {shlex.quote(command)}"


    def psh(profile, command):
        return dev(f"cd src; ${psh}/bin/psh --profile {profile} -c {shlex.quote(command)}")


    machine.succeed(dev("mkdir -m 700 .ssh src; ssh-keygen -qt ed25519 -N \"\" -f .ssh/id_ed25519"))
    machine.succeed(dev("cp .ssh/id_ed25519.pub .ssh/authorized_keys; ssh-keyscan localhost >.ssh/known_hosts"))
    machine.succeed(dev("git config --global user.name a; git config --global user.email a@b"))
    machine.succeed(dev("git init -q repo; echo text >file; ln -s /bin/sh sh"))
    for profile, command in [
        ("push", "rsync localhost:file remote"),
        ("git", "git clone -q localhost:repo repo"),
        ("git", "git -C repo commit -q --allow-empty -m one"),
        ("git", "git -C repo push -q origin HEAD:refs/heads/new"),
        ("links", "env /bin/sh ${copy}"),
    ]:
        machine.succeed(psh(profile, command))
    assert "text" in machine.succeed("cat /home/dev/src/file")
    assert "/home/dev/sh: a symbolic link" in machine.fail(psh("mine", ":") + " 2>&1")
  '';
}
