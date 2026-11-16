# XCU 2.6.5: quoted expansion does not split.
x='a b'
set -- "$x"
echo $#
