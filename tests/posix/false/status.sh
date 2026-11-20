# XCU false: the status is 1, also with arguments.
false
echo $?
false -x anything
echo $?
PATH=/nonexistent false
echo "builtin=$?"
