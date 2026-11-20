# XCU 2.9.1.1: assignments before a regular built-in last only for that command, and a
# redirection error does not end the shell.
x=1 true
echo "x=$x"
true >missing/file
echo "redirect=$?"
