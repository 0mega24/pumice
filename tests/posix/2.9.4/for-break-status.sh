# XCU 2.14.3: break ends the loop with 0.
for i in 1; do false; break; done; echo $?
