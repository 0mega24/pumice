# XCU 2.9.3: and-or lists run by the status, left to right.
false || echo ok
true || echo no
true && echo yes
false && echo a || echo b
true || false && echo c
false; true
