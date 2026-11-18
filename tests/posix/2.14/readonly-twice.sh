# XCU 2.8.1: readonly with a value on a read-only variable ends the shell with 2.
readonly x=1
readonly x=2
echo not reached
