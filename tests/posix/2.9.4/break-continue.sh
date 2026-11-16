# XCU 2.14.3: break and continue with a level.
for i in 1 2; do for j in a b; do [ $j = b ] && continue 2; echo $i$j; done; done
