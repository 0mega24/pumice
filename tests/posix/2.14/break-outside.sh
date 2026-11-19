# XCU 2.14.3: break outside a loop does nothing.
break; echo $?; continue 3; echo $?
