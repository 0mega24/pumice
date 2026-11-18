# XCU 2.5.2: "$@" with no parameter gives no field.
set --
printf '[%s]' "$@"; echo
printf '[%s]' x"$@"y; echo
printf '[%s]' "$@" a; echo
