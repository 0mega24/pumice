# XCU 2.7: the shell expands a target once, also for an external command.
/bin/echo hi >${z=f}
echo "$z"
cat f
/bin/echo ho >$(echo g >h; echo f)
cat h f
