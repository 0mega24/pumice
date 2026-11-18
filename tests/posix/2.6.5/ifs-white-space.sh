# XCU 2.6.5: IFS white space around a non-white-space IFS byte is one separator.
IFS=' :'
x=' a : b  c::d : :e : '
printf '[%s]' $x; echo
