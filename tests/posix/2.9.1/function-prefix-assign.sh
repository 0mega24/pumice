# XCU 2.9.1: an assignment before a call holds only for the call.
x=1
f() { echo $x; }
x=2 f
echo $x
