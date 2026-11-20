# XCU ulimit: errors give status 2.
ulimit -n abc
echo $?
ulimit -z
echo $?
ulimit -n 10 20
echo $?
ulimit -a 10
echo $?
ulimit -n 20
ulimit -Sn 50 2>/dev/null
echo $?
