# XCU 2.14.3: operands after n are ignored.
for i in 1 2; do echo $i; break 1 junk; done
