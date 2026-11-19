# XCU 2.14 return: a return in a subshell ends the subshell.
f() { (return 4); echo $?; }
f
