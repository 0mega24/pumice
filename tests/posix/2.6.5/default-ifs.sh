# XCU 2.6.5: unquoted expansion splits on IFS.
x='a  b	c'
set -- $x
echo $#
