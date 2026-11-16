# XCU 2.9.4.5: while loops until the test fails.
i=0
while [ $i -lt 3 ]; do echo $i; i=$((i + 1)); done
