# XCU 2.5.2: "$@" gives one field for each parameter.
set -- 'a b' c ''
printf '[%s]' "$@"; echo
printf '[%s]' "${@}"; echo
set -- 'a b'
printf '[%s]' "$@"; echo
