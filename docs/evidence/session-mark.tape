# Evidence for decision 0065: a bash bomb and jobs with setsid end at the limit of the session, a server of a normal run and one after a timeout live, and one bad option. Record: docs/evidence/record.sh session-mark

Output target/evidence/session-mark.gif
Output target/evidence/session-mark.txt

Set Shell "bash"
Set FontSize 22
Set LineHeight 1.0
Set Width 1500
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && export HOME="$d" && unset XDG_CONFIG_HOME ENV && cd "$d" && ulimit -c 0 && clear` Enter
Show

# Another program: 200 processes, the half of them with a kernel session of their own. A small limit, to spare the host.
Type `echo 'while :; do setsid sleep 61 & sleep 61 & done' >bomb` Enter Sleep 500ms
Type `psh --agent --limits pids=200 -c 'bash bomb 2>/dev/null'; echo "status $?"` Sleep 300ms Enter Sleep 5s
Type `ps -C sleep -o args= | grep -c 'sleep 61'` Enter Sleep 1s
Type "clear" Enter Sleep 600ms
Type `x=$(psh --agent -c 'sleep 62 >/dev/null 2>&1 & echo $!'); echo "back at once, server $x"` Enter Sleep 2s
Type `ps -o pid,args -p $x; kill $x` Enter Sleep 1s
Type `psh --timeout 1 -c 'set -m; sleep 63 & setsid sh -c "echo \$\$ >pid; exec sleep 64" & while :; do :; done'; echo "status $?"` Enter Sleep 3s
Type `ps -C sleep -o pid,args | grep 'sleep 6[34]'` Enter Sleep 1s
Type `psh --limits pids=0 -c :; echo "status $?"` Enter Sleep 1500ms

Hide
Type `kill $(cat pid); cd / && rm -rf "${d:?}"` Enter Sleep 500ms
