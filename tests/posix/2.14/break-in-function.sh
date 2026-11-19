# XCU 2.14.3: break in a function body does not stop the loop of the caller.
f() { break; echo in; }
for i in 1 2; do f; echo $i; done
