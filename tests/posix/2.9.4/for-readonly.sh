# XCU 2.9.4.3: a read-only loop variable ends the shell with 2.
readonly r
for r in x; do echo body; done
echo not reached
