# XCU 2.9.4.5: until loops until the test succeeds.
i=0
until [ $i -ge 2 ]; do echo $i; i=$((i + 1)); done
