# XCU 2.6.2: ${v?} without a word writes a message.
unset x
echo ${x?}
echo not reached
