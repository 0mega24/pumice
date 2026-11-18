# XCU 2.6.5: an empty IFS does no split.
IFS=
x='a b:c'
printf '[%s]' $x; echo
