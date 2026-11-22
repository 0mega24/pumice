# XCU 2.7.5, 2.7.6: the descriptor in n>&word must be open for output, and in n<&word for input.
exec 3</dev/null
echo "a" >&3
echo "status $?"
