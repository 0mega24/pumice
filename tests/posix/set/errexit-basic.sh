# set -e: the shell exits after a command that fails.
set -e
echo a
false
echo not-reached
