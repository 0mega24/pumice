# XCU 2.6.1: an empty HOME gives an empty prefix.
HOME=
echo ~ ~/a "[~]"
x=~/b; echo "$x"
