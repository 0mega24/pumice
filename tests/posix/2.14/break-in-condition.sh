# XCU 2.14.3: break in the condition of a while.
while break; do echo no; done; echo $?
