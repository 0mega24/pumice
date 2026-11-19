# XCU 2.14 unset -f: removes the function.
f() { echo f; }
unset -f f
f
echo $?
