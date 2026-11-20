# set -n: the shell reads the commands and does not run them.
echo a
set -n
echo not-reached
false
