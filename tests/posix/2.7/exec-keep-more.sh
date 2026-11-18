# XCU 2.7: exec without a command keeps its redirections.
exec 3>&1 >f; echo a; exec >&3; cat f
