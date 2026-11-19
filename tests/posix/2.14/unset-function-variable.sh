# XCU 2.14 unset: without -f only the variable goes.
f() { echo fn; }
f=1
unset f
f
unset -v f
echo $?
