# XCU 2.9.1: an assignment-only command has the status of its last substitution.
x=$(false); echo $?
x=$(false) y=$(true); echo $?
x=$(exit 3) y=$?; echo "$y $?"
x=1; echo $?
