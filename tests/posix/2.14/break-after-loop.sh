# XCU 2.14: after a loop ends, break is outside a loop again and does nothing.
while false; do :; done; break; echo after
for i in 1; do :; done; continue; echo again
