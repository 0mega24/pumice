# XCU 2.14 dot: the search of PATH passes over a file that can not be read, as in dash.
mkdir p1 p2
echo 'echo no' >p1/lib
echo 'echo yes' >p2/lib
chmod 333 p1/lib
PATH=$PWD/p1:$PWD/p2:$PATH
. lib
