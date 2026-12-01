#!/usr/bin/env python3
"""Time from the start of an interactive shell to its first drawn prompt, in a pseudo-terminal.

usage: first-prompt.py RUNS PSH   prints `shell<TAB>mean ms<TAB>sd ms` for psh, zsh and fish, for psh and
zsh with only starship (`psh+starship`, `zsh+starship`), and for psh with many plugins (`psh heavy`).
Each shell runs with its reference config (bench/configs) in a scratch HOME. The prompt of every
config ends in `READY> `: that text on the terminal stops the clock. A first, unmeasured run lets
the shell write its caches (the zsh completion dump), as a daily shell has them.
"""
import fcntl, os, pty, select, shutil, signal, statistics, subprocess, sys, tempfile, termios, time

CONFIGS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "configs")
MARKER = b"READY> "


def setup(name, home):
    """Returns (argv, extra env, bytes to send at once) for the shell, with its files in home."""
    def put(src, dst):
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.copy(os.path.join(CONFIGS, src), dst)

    if name.endswith("+starship"):
        # Only starship, with the same starship.toml: its prompt ends in the marker too.
        put("starship.toml", f"{home}/starship.toml")
        env = {"STARSHIP_CONFIG": f"{home}/starship.toml"}
        if name.startswith("psh"):
            put("config-starship.lua", f"{home}/config/pumice/config.lua")
            env.update(XDG_CONFIG_HOME=f"{home}/config", XDG_DATA_HOME=f"{home}/data")
            return [PSH], env, b"\x1b[?0u"
        put("zshrc-starship", f"{home}/.zshrc")
        return ["zsh", "-i"], {**env, "ZDOTDIR": home}, b""
    if name in ("psh", "psh heavy"):
        put("config.lua", f"{home}/config/pumice/config.lua")
        put("pshrc", f"{home}/.pshrc")
        env = {"XDG_CONFIG_HOME": f"{home}/config", "XDG_DATA_HOME": f"{home}/data"}
        if name == "psh heavy":
            put("starship.toml", f"{home}/starship.toml")
            env["STARSHIP_CONFIG"] = f"{home}/starship.toml"
            with open(os.path.join(CONFIGS, "config-heavy.lua")) as heavy:
                with open(f"{home}/config/pumice/config.lua", "a") as config:
                    config.write(heavy.read())
            if not os.path.exists(f"{home}/src"):
                install_plugins(home, env)
        # The answer of a terminal that has the kitty keyboard protocol, so psh does not wait for it.
        return [PSH], env, b"\x1b[?0u"
    if name == "zsh":
        put("zshrc", f"{home}/.zshrc")
        return ["zsh", "-i"], {"ZDOTDIR": home}, b""
    put("config.fish", f"{home}/config/fish/config.fish")
    return ["fish", "-i"], {"XDG_CONFIG_HOME": f"{home}/config", "XDG_DATA_HOME": f"{home}/data"}, b""


def install_plugins(home, env):
    """Makes a git repository of each plugin in configs/plugins and installs it with `plugin add`."""
    env = {**os.environ, **env, "HOME": home, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}
    git = ["git", "-c", "user.name=bench", "-c", "user.email=bench@example.invalid"]
    for name in sorted(os.listdir(os.path.join(CONFIGS, "plugins"))):
        repo = f"{home}/src/{name}"
        shutil.copytree(os.path.join(CONFIGS, "plugins", name), repo)
        for args in (["init", "-q"], ["add", "."], ["commit", "-qm", "bench"]):
            subprocess.run([*git, "-C", repo, *args], env=env, check=True)
        add = [PSH, "-c", 'plugin add "file://$1"', "psh", repo]
        added = subprocess.run(add, env=env, capture_output=True, text=True)
        if added.returncode:
            sys.exit(f"plugin add {name}: {added.stderr}")


def once(name, home):
    argv, extra, first = setup(name, home)
    env = {**os.environ, "HOME": home, "TERM": "xterm"}
    env.pop("PS1", None)
    env.update(extra)
    master, slave = pty.openpty()
    start = time.perf_counter()
    child = subprocess.Popen(
        argv, stdin=slave, stdout=slave, stderr=slave, cwd=home, env=env, start_new_session=True,
        preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0),
    )
    os.close(slave)
    if first:
        os.write(master, first)
    seen = b""
    deadline = start + 10
    while MARKER not in seen:
        left = deadline - time.perf_counter()
        if left <= 0 or not select.select([master], [], [], left)[0]:
            sys.exit(f"{name}: no prompt in 10 s; output: {seen[-200:]!r}")
        try:
            chunk = os.read(master, 65536)
        except OSError:
            sys.exit(f"{name}: ended before its prompt; output: {seen[-200:]!r}")
        seen += chunk
        # fish asks for the device attributes and waits for the answer.
        if b"\x1b[c" in chunk or b"\x1b[0c" in chunk:
            os.write(master, b"\x1b[?62;c")
    elapsed = (time.perf_counter() - start) * 1000
    os.killpg(child.pid, signal.SIGKILL)
    child.wait()
    os.close(master)
    # A config that fails still draws a prompt, and is faster than one that works.
    if name.startswith("psh") and b"psh: " in seen:
        sys.exit(f"{name}: an error before its prompt; output: {seen[-400:]!r}")
    return elapsed


def main():
    global PSH
    runs, PSH = int(sys.argv[1]), sys.argv[2]
    root = tempfile.mkdtemp(prefix="first-prompt.", dir=os.environ.get("TMPDIR", "/tmp"))
    try:
        for name in ("psh", "zsh", "fish", "psh+starship", "zsh+starship", "psh heavy"):
            home = f"{root}/{name}"
            os.makedirs(home)
            once(name, home)
            times = [once(name, home) for _ in range(runs)]
            print(f"{name}\t{statistics.mean(times):.2f}\t{statistics.stdev(times):.2f}")
    finally:
        shutil.rmtree(root)


main()
