# In posix mode `read -a` is an illegal option, as in dash.
(set -o posix) 2>&- && set -o posix
echo 'a b' | { read -a arr; echo $?; }
