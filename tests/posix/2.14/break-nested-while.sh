# XCU 2.14.3: continue 2 from a while inside a for.
for i in 1 2; do while :; do continue 2; done; done; echo end
