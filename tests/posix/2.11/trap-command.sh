# XCU 2.11: a trap command runs when the signal arrives.
trap 'echo got' USR1
kill -USR1 $$
echo after
