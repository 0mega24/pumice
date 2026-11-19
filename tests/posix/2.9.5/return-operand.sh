# XCU 2.14 return: the first operand is the status; more operands are ignored.
f() { return 1 2; }
f
echo $?
