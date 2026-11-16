# XCU 2.14: readonly stops later assignment.
readonly x=1
(x=2) 2>/dev/null
echo $?
echo $x
