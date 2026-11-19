# XCU 2.6.6: set -f turns off pathname expansion.
mkdir d
: >d/a
set -f
echo d/*
