# XCU 2.6.5: each non-white-space IFS byte ends a field; a trailing one gives no empty field.
IFS=:
x=':a::b:'
printf '[%s]' $x; echo
x=a::
printf '[%s]' $x; echo
