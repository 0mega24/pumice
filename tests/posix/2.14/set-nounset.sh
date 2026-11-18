# XCU 2.6.2: with set -u, the expansion of an unset parameter ends the shell with 2.
set -u
echo $nope
echo not reached
