# In posix mode `cmd &>file` is `cmd &` and then `>file`, as in dash.
(set -o posix) 2>&- && set -o posix
cd "$TMP" || exit 1
echo out >o &>a
wait
cat o; echo --; cat a
