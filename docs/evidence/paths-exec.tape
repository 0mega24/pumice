# Evidence for psh-uyl.22: in a restricted profile a copy in a written folder does not execute, `paths.exec` permits a helper, and a program that the user can write refuses the start. The program paths are those of NixOS. The policy is that of `PSH_TEST_POLICY_ROOT`, so build first with: cargo build -p psh --features test-hooks. Record: docs/evidence/record.sh paths-exec

Output target/evidence/paths-exec.gif
Output target/evidence/paths-exec.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 20ms

# The folder is not in /tmp, which a private one covers. `helper` is `dev` with `paths.exec`. It lists the file, not its
# folder, so that the shell adds the interpreter of the `#!` line.
Hide
Type `d=$(mktemp -d /var/tmp/psh.XXXX) && export PSH_TEST_POLICY_ROOT=$d PATH="$PWD/target/debug:$PATH" && cd "$d" && chmod 755 . && mkdir tools work && printf '#!/bin/sh\necho hello from $0\n' >tools/hello && chmod 755 tools/hello` Enter
Type `bin=/run/current-system/sw/bin && dev() { printf '%s\n' "[profile.$1]" "commands = [{ path = \"$bin/cp\", args = [\"*\"] }," "  { path = \"$bin/env\", args = [\"*\"] }]" "env.set.PATH = \"$bin\"" "paths.read = [\"/nix/store\", \"$d\"]" "paths.write = [\"$d/work\"]"; }` Enter
Type `{ dev dev; echo; dev helper; printf '%s\n' "paths.exec = [\"$d/tools/hello\"]" '' '[profile.overlap]' "commands = [{ path = \"$d/work/copy\" }]" "paths.write = [\"$d/work\"]"; } >restricted.toml && chmod 644 restricted.toml && PS1='$ ' && clear` Enter
Sleep 500ms
Show

Type "cat restricted.toml" Sleep 300ms Enter Sleep 5s
Type "clear" Enter Sleep 500ms
Type "# A copy in the written folder, started through env." Enter Sleep 500ms
Type "psh --profile dev -c 'cp tools/hello work/copy'; echo $?" Sleep 400ms Enter Sleep 1500ms
Type "psh --profile dev -c 'env work/copy'; echo $?" Sleep 400ms Enter Sleep 2500ms
Type "# A file that is only read does not execute either." Enter Sleep 500ms
Type "psh --profile dev -c 'env tools/hello'; echo $?" Sleep 400ms Enter Sleep 2500ms
Type "# paths.exec permits the helper, and still not the copy." Enter Sleep 500ms
Type "psh --profile helper -c 'env tools/hello'; echo $?" Sleep 400ms Enter Sleep 2500ms
Type "psh --profile helper -c 'env work/copy'; echo $?" Sleep 400ms Enter Sleep 2500ms
Type "# A listed program that the user can write: no start." Enter Sleep 500ms
Type "psh --profile overlap -c work/copy; echo $?" Sleep 400ms Enter Sleep 4s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
