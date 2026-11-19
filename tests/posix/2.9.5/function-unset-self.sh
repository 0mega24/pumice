# XCU 2.9.5: a function that unsets itself finishes its body.
f() { unset -f f; echo body; }
f
f
echo $?
