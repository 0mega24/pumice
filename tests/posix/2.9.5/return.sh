# XCU 2.9.5: return gives the status of the call.
f() { return 4; echo no; }
f
echo $?
