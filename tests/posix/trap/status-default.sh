# XCU exit: with no operand in a trap action, the status is the one before the action.
trap '(exit 2); exit' USR1
(exit 1)
kill -s USR1 $$
