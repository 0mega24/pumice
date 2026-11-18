# XCU 2.6.3: a quoted substitution is one field; an unquoted one is split.
echo "$(echo "a  b")" $(echo "c  d")
echo "$(echo "$(echo "x  y")")"
set -- "$(echo 1 2)" $(echo 3 4)
echo $#
