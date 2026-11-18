# XCU 2.8.1: export of a read-only variable with a value ends the shell with 2.
readonly x=1
export x=2
echo not reached
