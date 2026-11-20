# XCU 2.14 dot: the status is that of the last command of the file, or 0 for an empty file.
: >empty
echo false >last
false
. ./empty
echo "empty=$?"
. ./last
echo "last=$?"
