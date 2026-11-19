# XCU 2.14 return: return in a loop in a function ends the call.
f() { while :; do return 5; done; echo no; }
f
echo $?
