# XCU 2.14: unset -f with no function is not an error.
unset -f nothing
echo $?
