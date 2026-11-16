# XCU 2.6.6: set -f turns off pathname expansion.
mkdir d && cd d
: >a
set -f
echo *
