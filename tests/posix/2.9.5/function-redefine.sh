# XCU 2.9.5: a function that redefines itself finishes its old body.
f() { f() { echo new; }; echo old; }
f
f
