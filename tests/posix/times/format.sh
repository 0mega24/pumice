# XCU times: two lines, each with the user and system time as XmY.ZZZZZZs.
times | grep -c '^[0-9]*m[0-9]*\.[0-9]\{6\}s [0-9]*m[0-9]*\.[0-9]\{6\}s$'
times >/dev/null
echo $?
old=$PATH
PATH=/nonexistent
times >/dev/null
s=$?
PATH=$old
echo $s
