# XCU 2.6.4: an unset or empty variable is 0; a value with blanks and a sign is a number.
unset u
e=
p=" 7 "
n=-4
echo $((u + 1)) $((e + 1)) $((p + 1)) $((n * 2))
