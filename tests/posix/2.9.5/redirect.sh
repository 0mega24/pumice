# XCU 2.9.5: a redirection on the definition applies to each call.
f() { echo a; } >g
f
cat g
