# XCU true: the status is 0, also with arguments.
true
echo $?
true -x anything
echo $?
PATH=/nonexistent true
echo "builtin=$?"
