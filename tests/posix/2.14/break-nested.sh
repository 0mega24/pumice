# XCU 2.14.3: break 2 leaves two loops.
for i in 1 2; do for j in a b; do echo $i$j; break 2; done; done; echo end
