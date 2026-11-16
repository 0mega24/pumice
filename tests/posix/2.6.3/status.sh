# XCU 2.6.3: the status of an assignment-only command is that of the last substitution.
x=$(exit 3)
echo $?
