# XCU 2.8.1: command removes the special properties, so an error does not end the shell.
command set -z
echo "set=$?"
command shift 5
echo "shift=$?"
command : >missing/file
echo "redirect=$?"
command exit 7
echo not reached
