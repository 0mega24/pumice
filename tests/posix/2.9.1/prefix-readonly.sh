# XCU 2.9.1.1: an assignment to a read-only variable before a command ends the shell with 2.
readonly x=1
x=2 true
echo not reached
