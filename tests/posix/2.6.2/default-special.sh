# XCU 2.6.2: $@ and $* are unset when there are no positional parameters.
set --
echo "[${@-a}][${*:-b}][${#-c}]"
set -- ""
echo "[${@-a}][${@:-b}][${1:-c}][${1-d}]"
