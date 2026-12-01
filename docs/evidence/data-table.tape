# The table of the |> pipeline and from ssv, in a psh built with data. Record, from the repo root:
# nix develop -c cargo build -p psh --features data && docs/evidence/record.sh data-table

Output target/evidence/data-table.gif
Output target/evidence/data-table.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1200
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && export HOME=$PWD && unset PS1 NO_COLOR XDG_DATA_HOME XDG_CONFIG_HOME` Enter
Type `printf 'USER   PID %%CPU %%MEM COMMAND\nann   4121 12.4  3.0 cargo\nroot     1  0.0  0.1 init\nbob   3310 31.0  9.5 firefox\n' >ps.txt` Enter
Type `printf 'Filesystem      Size  Used Avail Use%% Mounted on\n/dev/sda2       511G  342G  168G  68%% /\n/dev/sda1      1022M   67M  956M   7%% /boot\n/dev/sdb        128G  4.4G  122G   4%% /home\n' >df.txt` Enter
Type `printf '#!/bin/sh\ncat "$HOME/ps.txt"\n' >ps && chmod +x ps && PATH=$PWD:$PATH && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "# the example of the README" Enter Sleep 600ms
Type "ps aux |> from ssv -m 1 |> where %CPU > 10 |> select PID COMMAND %CPU" Sleep 500ms Enter Sleep 3500ms
Type "clear" Enter Sleep 500ms
Type "# df -h as it writes it, with aligned columns" Enter Sleep 600ms
Type "cat df.txt" Sleep 300ms Enter Sleep 2500ms
Type "cat df.txt |> from ssv -a" Sleep 300ms Enter Sleep 3500ms
Type "clear" Enter Sleep 500ms
Type "# a narrow terminal: cells are cut, then columns go" Enter Sleep 600ms
Type "stty cols 30" Sleep 300ms Enter Sleep 800ms
Type "cat df.txt |> from ssv -a" Sleep 300ms Enter Sleep 3500ms
Type "# a bad option" Enter Sleep 600ms
Type "cat df.txt |> from ssv -m 0" Sleep 300ms Enter Sleep 3s
Type "exit" Sleep 300ms Enter Sleep 1500ms

Hide
Type `d=$HOME && cd / && rm -rf "${d:?}"` Enter Sleep 1s
