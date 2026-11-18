# XCU 2.6.1: the result is not split and not a pattern.
HOME="/a b"
echo ~ ~/c
set -- ~
echo $#
HOME="/*"
echo ~
unset x
