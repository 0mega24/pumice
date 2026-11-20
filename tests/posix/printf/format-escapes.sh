# XCU printf: escapes in the format, and the format use again for the arguments left.
PATH=/nonexistent
printf 'a\tb\\c\101\60\n'
printf 'a\qb\n'
printf '%s\n' a b c
printf '%s=%s\n' a 1 b 2 c
printf '%s %s %s\n' 1
printf 'no conversion\n' ignored args
printf '%d %d\n' 1 2 3
printf '%s|' a b c; echo
printf '%s'; echo
printf '%d|%s|\n'
printf -- '-%s\n' x
