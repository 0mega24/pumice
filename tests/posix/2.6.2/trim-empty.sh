# XCU 2.6.2: empty pattern, empty value, unset value.
x=
echo "[${x#*}][${x%%*}][${x#a}]"
x=abc
echo ${x#} ${x%} ${x##} ${x%%}
unset y
echo "[${y#a}][${y%a}]"
