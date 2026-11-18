# XCU 2.14: unset -v removes a variable; the last of -f and -v counts.
x=1
unset -v x
echo "[${x-gone}]"
y=1
unset -f -v y
echo "[${y-gone}]"
