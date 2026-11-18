# XCU 2.14: set -a exports each variable that is assigned.
set -a
x=1
sh -c 'echo $x'
