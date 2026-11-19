# XCU 2.6.6: an unquoted expansion is a pattern; a quoted one is not.
mkdir d
: >d/a; : >d/b
x="d/*"
echo $x
echo "$x"
