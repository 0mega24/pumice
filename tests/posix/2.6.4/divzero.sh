# XCU 2.6.4: division by zero is an expansion error; nothing runs after it.
echo before
echo $((1 / 0))
echo after
