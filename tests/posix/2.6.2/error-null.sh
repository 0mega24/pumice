# XCU 2.6.2: ${v?w} is no error for a null v; ${v:?w} is.
x=
echo "[${x?m}]"
(echo ${x:?m}) 2>/dev/null
echo $?
(echo ${y?}) 2>/dev/null
echo $?
