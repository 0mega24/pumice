# XCU 2.9.1: the words expand before the targets, and these before the assignments.
: >log
a=$(echo A >>log) /bin/echo $(echo W >>log) >$(echo R >>log; echo f)
cat log
: >log
a=$(echo A >>log) : $(echo W >>log) >$(echo R >>log; echo f)
cat log
: >log
a=$(echo A >>log) >$(echo R >>log; echo f) b=$(echo B >>log)
cat log
