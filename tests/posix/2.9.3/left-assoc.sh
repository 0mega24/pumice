# XCU 2.9.3: && and || have equal precedence, left to right.
false && echo a || echo b
true || echo a && echo b
