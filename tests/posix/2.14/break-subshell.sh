# XCU 2.14.3: break in a subshell does not stop the loop.
for i in 1 2; do (break); echo $i; done
