# XCU 2.9.4.3: for over "$@" keeps each parameter whole.
set -- "a b" c
for i in "$@"; do echo "[$i]"; done
