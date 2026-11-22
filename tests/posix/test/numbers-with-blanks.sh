# XCU test: white space around an integer operand is accepted (dash, yash).
test " 5" -eq " 5 " && echo equal
[ " 6 " -gt 5 ] && echo greater
