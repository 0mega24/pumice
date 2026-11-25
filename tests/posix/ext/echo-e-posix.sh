# In posix mode these are text, as in dash.
(set -o posix) 2>&- && set -o posix
echo -e 'a\tb'
echo -ne x
echo -E x
echo -n -e y
