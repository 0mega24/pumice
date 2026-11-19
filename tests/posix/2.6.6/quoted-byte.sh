# XCU 2.6.6: a quoted pattern byte is plain.
mkdir d
: >d/a; : >d/"*"
echo d/"*"
echo d/\*
echo d/a"*"
echo d/a*
