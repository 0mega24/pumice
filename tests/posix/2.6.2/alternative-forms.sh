# XCU 2.6.2: ${v+w} and ${v:+w} for unset, null and set v.
unset x
echo "[${x+w}][${x:+w}]"
x=
echo "[${x+w}][${x:+w}]"
x=1
echo "[${x+w}][${x:+w}]"
set --
echo "[${@+w}]"
set -- a
echo "[${@+w}][${*:+w}]"
