# XCU 2.6.2: colon form treats null as unset.
x=
echo "[${x:-w}][${x-w}]"
