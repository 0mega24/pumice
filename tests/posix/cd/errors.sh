# XCU cd: a folder that does not exist, a file, a bad option, extra operands.
mkdir d
: >f
cd nonexistent
echo $?
cd f
echo $?
cd -x
echo $?
cd d extra
echo $?
cd -L -P d
echo $?
