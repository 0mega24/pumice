# XCU 2.14.3: continue gives the loop status 0.
for i in 1 2; do false; continue; done; echo $?
