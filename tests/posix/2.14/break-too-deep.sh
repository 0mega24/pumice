# XCU 2.14.3: break above the depth stops all loops.
for i in 1 2; do break 5; echo no; done; echo $?
