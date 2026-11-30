# Records docs/demo/locked-down.gif: agent mode, the footgun guard and a restricted profile with its layers.
# Run from the repo root in the dev shell:
#   make build && nix develop -c nix shell nixpkgs#vhs -c vhs docs/demo/locked-down.tape
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.
# Needs Landlock (Linux 6.2) and unprivileged user namespaces. The debug build reads the profile from a scratch
# folder (spec/decisions/0041); a release build reads only /etc/pumice.

Output docs/demo/locked-down.gif

Set Shell "bash"
Set FontSize 26
Set LineHeight 1.0
Set Width 1120
Set Height 720
Set Padding 28
# Colors from the author's Ghostty config.
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `d=$(mktemp -d) && export PATH="$PWD/target/debug:$PATH" HOME="$d" PSH_TEST_POLICY_ROOT="$d/policy" && mkdir -m 755 "$d/policy" "$d/work" "$d/safe" && cd "$d/work" && echo 'ship it' > todo.txt` Enter
# A stand-in for rm: should the guard ever let `rm -rf /` through, nothing is removed.
Type `printf '#!/bin/sh\necho NOT REFUSED\n' > "$d/safe/rm" && chmod 755 "$d/safe/rm" && printf '%s\n' 'PATH="$HOME/safe:$PATH"' "PS1='psh> '" > "$d/.pshrc"` Enter
Type `printf '%s\n' '[profile.demo]' 'interactive = true' "commands = [{ path = '$(command -v cat)', args = ['*'] }, { path = '$(command -v curl)', args = ['*'] }]" "paths = { read = ['/nix/store', '$d/work'] }" "env = { keep = ['TERM'], set = { PATH = '$PATH', PS1 = 'locked> ' } }" "layers = { net = false, tmp = 'shared' }" > "$d/policy/restricted.toml" && chmod 644 "$d/policy/restricted.toml" && clear` Enter
Type "psh" Enter
Sleep 1500ms
Type "clear" Enter
Sleep 500ms
Show

# Agent mode: strict, with errors as JSON, and a time limit with the status of timeout(1).
Type `psh --agent -c 'echo "$unset"'` Sleep 300ms Enter Sleep 1500ms
Type `psh --agent --timeout 1 -c 'sleep 5'; echo $?` Sleep 300ms Enter Sleep 2500ms

# The footgun guard of an interactive shell.
Type "rm -rf /" Sleep 500ms Enter Sleep 2000ms

# Restricted mode: the profile lists cat and curl, one folder to read, and no network.
Type "clear" Enter
Type "psh --profile demo" Sleep 300ms Enter Sleep 800ms
Type "cat todo.txt" Enter Sleep 900ms
Type "ls" Enter Sleep 1200ms
Type "cat todo.txt | cat" Enter Sleep 1200ms
Type "echo $(cat todo.txt)" Enter Sleep 1200ms
Type "cat /etc/passwd" Enter Sleep 1200ms
Type "curl -sS http://1.1.1.1" Enter Sleep 3000ms

Hide
Ctrl+D
Sleep 300ms
Ctrl+D
Sleep 300ms
Type `cd / && rm -rf "${d:?}"` Enter
Sleep 500ms
