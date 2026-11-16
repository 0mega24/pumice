# XCU 2.6.5: non-blank IFS characters make empty fields.
IFS=:
x=a::b
set -- $x
echo $#
