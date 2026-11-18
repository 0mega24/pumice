# XCU 2.14: set with no operands lists the variables, quoted for the shell.
x='a b'; y="it's"; z=
set | grep -E '^[xyz]='
