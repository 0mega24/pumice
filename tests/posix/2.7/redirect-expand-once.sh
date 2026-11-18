# XCU 2.7: the shell expands a target once, also for an external command.
env echo hi >${z=f}
echo "$z"
cat f
env echo ho >$(echo g >h; echo f)
cat h f
