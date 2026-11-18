# XCU 2.6.5: only the bytes of an expansion split.
IFS=:
x=e:f
printf '[%s]' a:b 'c:d' "$x" \g:h; echo
