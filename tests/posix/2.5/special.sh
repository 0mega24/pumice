# XCU 2.5.2: $* and $@ in double quotes.
set -- 'a b' c
for x in "$@"; do echo "[$x]"; done
for x in "$*"; do echo "[$x]"; done
