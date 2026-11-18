# XCU 2.9.1.4: an assignment to PATH before a command is used for its search.
PATH=/nonexistent ls 2>/dev/null
echo $?
