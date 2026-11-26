# trap: with more operands after it, the first one is the action unless it is a number, also when it
# is the name of a condition (XCU trap).
"$SH" -c 'trap "echo bye" EXIT; trap exit USR1; kill -s USR1 $$; echo no'; echo $?
"$SH" -c 'trap exit INT TERM; kill -s TERM $$; echo no'; echo $?
"$SH" -c 'int() { echo ran; }; trap int USR1; kill -s USR1 $$; echo yes'; echo $?
"$SH" -c 'trap "echo no" EXIT; trap exit; echo done'
"$SH" -c 'trap "echo no" USR1; trap 10 12; trap; echo done'
"$SH" -c 'trap "echo yes" exit'
