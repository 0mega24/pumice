# XCU 2.9.4.1: case matches patterns in order.
x=abc
case $x in
  a) echo one ;;
  a*|b*) echo two ;;
  *) echo three ;;
esac
