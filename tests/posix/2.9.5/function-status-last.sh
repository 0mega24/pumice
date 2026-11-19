# XCU 2.9.5: the status of a call is the status of its last command.
f() { false; }
f
echo $?
g() { true; }
g
echo $?
