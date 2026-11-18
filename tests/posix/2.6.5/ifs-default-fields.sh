# XCU 2.6.5: with IFS unset, white space splits and is dropped at the ends.
x=' a  b	c
d '
printf '[%s]' $x; echo
