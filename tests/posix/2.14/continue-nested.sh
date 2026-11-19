# XCU 2.14.3: continue 2 goes on with the outer loop.
for i in 1 2; do for j in a b; do echo $i$j; continue 2; done; echo no; done
