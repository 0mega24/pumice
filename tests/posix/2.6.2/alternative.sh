# XCU 2.6.2: ${x:+w} uses w only when x is set and not null.
x=1
echo ${x:+w}
unset x
echo "[${x:+w}]"
