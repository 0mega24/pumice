# XCU ulimit: with no letter the limit of file size (-f) is used; unlimited is a value.
ulimit -f unlimited
echo $?
ulimit
ulimit -f
ulimit -f 100
ulimit
ulimit -f 200
echo $?
