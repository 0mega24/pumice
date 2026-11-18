# XCU 2.14: unset of a read-only variable is an error that ends the shell with 2.
readonly x=1
unset x
echo not reached
