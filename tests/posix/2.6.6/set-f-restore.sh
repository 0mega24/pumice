# XCU 2.6.6: set +f turns it on again.
mkdir d
: >d/a
set -f
echo d/*
set +f
echo d/*
