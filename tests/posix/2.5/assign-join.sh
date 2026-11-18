# XCU 2.5.2: in an assignment, $@ and $* join the parameters.
set -- 'a b' c
x="$@"; y=$*; z="$*"
printf '[%s]' "$x" "$y" "$z"; echo
IFS=:
x="$@"; y=$*; z="$*"
printf '[%s]' "$x" "$y" "$z"; echo
IFS=
x="$@"; y=$*
printf '[%s]' "$x" "$y"; echo
