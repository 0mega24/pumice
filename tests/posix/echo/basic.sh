# XCU echo: -n as the first argument only, and the arguments are joined with spaces.
PATH=/nonexistent
echo a b   c
echo
echo -n x
echo y
echo -n
echo -n -n z
echo -nn z
echo -e z
echo -- z
echo a -n
echo ''
echo '' ''
