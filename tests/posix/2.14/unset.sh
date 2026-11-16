# XCU 2.14: unset removes a variable.
x=1
unset x
echo "[${x-gone}]"
