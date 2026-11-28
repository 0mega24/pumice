# Evidence for psh-0tq.1: a refusal for a group-writable policy file, a selection by `--profile`, and `set +r`. A debug build reads the policy of `PSH_TEST_POLICY_ROOT`. Record: docs/evidence/record.sh restricted-policy

Output target/evidence/restricted-policy.gif
Output target/evidence/restricted-policy.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

# The policy is in a new folder of the user: only a debug build reads it.
Hide
Type `repo=$PWD && d=$(mktemp -d) && cd "$d" && chmod 755 . && export PSH_TEST_POLICY_ROOT=$d PATH="$repo/target/debug:$PATH"` Enter
Type `printf '%s\n' '[profile.backup]' 'interactive = false' '[profile.ops]' 'interactive = true' >restricted.toml && chmod 644 restricted.toml && clear` Enter
Show

Type "cat restricted.toml" Sleep 300ms Enter Sleep 1500ms
# The error case: a file that the group can write.
Type "chmod g+w restricted.toml" Sleep 300ms Enter Sleep 600ms
Type `psh --profile ops -c 'echo no'; echo "status $?"` Sleep 300ms Enter Sleep 2500ms
Type "chmod g-w restricted.toml && clear" Sleep 300ms Enter Sleep 600ms
Type `psh --profile backup; echo "status $?"` Sleep 300ms Enter Sleep 2s
Type `env -u PS1 psh --profile ops` Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "set -o | grep restricted" Sleep 300ms Enter Sleep 1s
Type "set +r" Sleep 300ms Enter Sleep 1500ms
Type "echo $-" Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
