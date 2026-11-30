# Evidence for psh-0tq.1: in a restricted shell with each layer, a network connect fails, a file of the real /tmp is not seen and a new one does not reach it, and a denied system call fails. A debug build reads the policy of `PSH_TEST_POLICY_ROOT`. The program paths are those of NixOS. Record: docs/evidence/record.sh restricted-seccomp

Output target/evidence/restricted-seccomp.gif
Output target/evidence/restricted-seccomp.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

# The policy is in a new folder of the user: only a debug build reads it. That folder is not in /tmp, which the shell covers.
Hide
Type `repo=$PWD && d=$(mktemp -d -p "$repo/target") && cd "$d" && chmod 755 . && export PSH_TEST_POLICY_ROOT=$d PATH="$repo/target/debug:$PATH"` Enter
Type `t=$(mktemp -d -p /tmp) && echo 'from the real /tmp' >"$t/real" && bin=/run/current-system/sw/bin` Enter
Type `{ printf '%s\n' '[profile.ops]' 'interactive = true' 'layers = { landlock = "required", seccomp = "default",' '  net = false, tmp = "private" }' 'paths = { read = ["/nix/store"], write = ["/tmp"] }' "env = { set = { PATH = \"$bin\", REAL = \"$t/real\" } }"; for p in bash cat ls touch unshare; do printf '[[profile.ops.commands]]\npath = "%s"\nargs = ["*"]\n' "$bin/$p"; done; } >restricted.toml && chmod 644 restricted.toml && clear` Enter
Show

Type "head -n 7 restricted.toml" Sleep 300ms Enter Sleep 2s
Type "clear" Enter Sleep 500ms
Type "env -u PS1 psh --profile ops" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type `bash -c ':</dev/tcp/127.0.0.1/22'; echo $?` Sleep 300ms Enter Sleep 2s
Type "cat $REAL; echo $?" Sleep 300ms Enter Sleep 1500ms
Type "touch /tmp/psh-mine; ls /tmp" Sleep 300ms Enter Sleep 1500ms
Type "unshare -U true; echo $?" Sleep 300ms Enter Sleep 2s
Ctrl+D Sleep 1s
Type "clear" Enter Sleep 500ms
Type `cat "$t/real"; ls /tmp/psh-mine` Sleep 300ms Enter Sleep 1500ms
Type "unshare -U true; echo $?" Sleep 300ms Enter Sleep 2s

Hide
Type `cd "$repo" && rm -rf "${d:?}" "${t:?}"` Enter Sleep 500ms
