# XCU 2.9.1: an assignment before a call is temporary.
x=1
f() { echo $x; }
x=2 f
echo $x
