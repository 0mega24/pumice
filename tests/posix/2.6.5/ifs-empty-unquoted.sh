# XCU 2.6.5: an unquoted empty expansion gives no field; a quoted one gives one.
x=
printf '[%s]' $x "$x" a$x""; echo
