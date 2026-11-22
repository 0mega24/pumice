# XCU 2.6.3: a command substitution of one simple command runs it as a child of the shell: $PPID in it is the shell.
a=$(sh -c 'echo $PPID')
[ "$a" = "$$" ] && echo same
(echo "$PPID") >ppid
[ "$PPID" = "$(cat ppid)" ] && echo same
