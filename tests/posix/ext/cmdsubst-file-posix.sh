# In posix mode `$(<file)` is a command that has only a redirection: the output is empty, as in dash.
(set -o posix) 2>&- && set -o posix
cd "$TMP" || exit 1
printf 'one\n' >f
x=$(<f); echo "[$x]"
