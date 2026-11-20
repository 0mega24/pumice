# XCU umask: bad numbers, modes and options give status 2 and do not change the mask.
umask 022
umask 0999
echo $?
umask 888
echo $?
umask u=z
echo $?
umask -x
echo $?
umask 022 077
echo $?
umask
old=$PATH
PATH=/nonexistent
umask 027
s=$?
PATH=$old
echo $s
umask
