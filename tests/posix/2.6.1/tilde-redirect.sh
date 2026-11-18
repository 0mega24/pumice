# XCU 2.6.1: a tilde in a redirection target.
HOME=$(/bin/pwd)
echo hi >~/f
cat <~/f
echo more >>~/f
cat f
