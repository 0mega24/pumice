# XCU 2.14.3: break with a non-number ends the shell with 2.
for i in 1; do break x; done
echo not reached
