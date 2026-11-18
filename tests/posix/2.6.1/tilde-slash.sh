# XCU 2.6.1: HOME is a single slash; no slash is joined or removed.
HOME=/
echo ~ ~/a
x=~/b:~; echo "$x"
