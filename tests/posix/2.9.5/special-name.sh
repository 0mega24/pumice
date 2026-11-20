# XCU 2.9.5: a function can not have the name of a special built-in; dash rejects it.
exit() { :; }
echo not reached
