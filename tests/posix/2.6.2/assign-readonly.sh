# XCU 2.6.2: a set read-only variable is not assigned, so there is no error.
readonly r=1
echo ${r=z} ${r:=z}
