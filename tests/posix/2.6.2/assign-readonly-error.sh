# XCU 2.6.2: assigning an unset read-only variable is an expansion error.
readonly r
echo ${r:=z}
echo not reached
