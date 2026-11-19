# XCU 2.14 return: with no operand the status is that of the last command.
f() { false; return; }
f
echo $?
