# XCU echo: -n as the first argument only, and the arguments are joined with spaces.
PATH=/nonexistent
echo a b   c
echo
echo -n x
echo y
echo -n
echo -n -n z
echo -nn z
# `-e` is an option in the default mode (0035); dash prints it.
(set -o posix) 2>&- && set -o posix
echo -e z
(set +o posix) 2>&- && set +o posix
echo -- z
echo a -n
echo ''
echo '' ''
