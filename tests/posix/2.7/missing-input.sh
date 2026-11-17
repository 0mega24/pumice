# XCU 2.8.1: a failed redirection on a command that is not special does not stop the shell.
cat <nonexistent 2>/dev/null
echo after
