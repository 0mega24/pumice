# XCU 2.5.2: "$*" joins the parameters with the first byte of IFS.
set -- 'a b' c ''
printf '[%s]' "$*"; echo
IFS=:
printf '[%s]' "$*"; echo
IFS=
printf '[%s]' "$*"; echo
IFS=':;'
printf '[%s]' "$*"; echo
set --
printf '[%s]' "$*"; echo
