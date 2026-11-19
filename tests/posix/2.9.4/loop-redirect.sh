# XCU 2.9.4: a redirection on a loop applies to all of it.
i=0; while [ $i -lt 2 ]; do echo $i; i=$((i + 1)); done >f
cat f
until true; do :; done <missing
echo $?
