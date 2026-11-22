# XCU 2.14 set -u: an unset variable in an arithmetic expansion is an expansion error.
echo $((x + 1))
set -u
x=2
echo $((x + 1))
echo $((y))
echo not reached
