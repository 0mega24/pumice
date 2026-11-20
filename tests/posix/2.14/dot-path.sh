# XCU 2.14 dot: a name with no slash is searched in PATH only, not in the current folder.
mkdir lib
echo 'echo from lib' >lib/inc
echo 'echo from here' >inc
PATH=$PWD/lib:$PATH
. inc
PATH=/nonexistent
. inc
echo not reached
