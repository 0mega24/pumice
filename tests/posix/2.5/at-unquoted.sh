# XCU 2.5.2: unquoted $@ and $*: each parameter is split.
set -- 'a b' 'c:d'
printf '[%s]' $@; echo
printf '[%s]' $*; echo
IFS=:
printf '[%s]' $@; echo
printf '[%s]' $*; echo
IFS=
printf '[%s]' $@; echo
printf '[%s]' $*; echo
