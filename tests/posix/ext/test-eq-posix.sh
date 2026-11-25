# In posix mode `==` is an unknown operator, as in dash.
(set -o posix) 2>&- && set -o posix
test a == a; echo $?
[ a == a ]; echo $?
[ a = a ]; echo $?
