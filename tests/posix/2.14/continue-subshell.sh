# XCU 2.14.3: continue in a subshell does not stop the loop.
for i in 1 2; do (continue); echo $i; done
