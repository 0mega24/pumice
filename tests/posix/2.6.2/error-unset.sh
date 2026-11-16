# XCU 2.6.2: ${x:?m} exits a non-interactive shell.
unset x
(echo ${x:?missing}; echo not reached)
echo $?
