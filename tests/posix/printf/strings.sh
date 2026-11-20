# XCU printf: %s, %c and %b with width and precision.
PATH=/nonexistent
printf '[%s][%5s][%-5s][%.2s][%5.2s][%-5.2s]\n' abc abc abc abc abc abc
printf '[%c][%3c][%-3c]\n' xyz xyz xyz
printf '[%.s][%.0s]\n' abc abc
printf '%b|\n' 'a\tb\\c\0101\101\nx'
printf '%b|\n' 'x\cy'
printf '[%6b][%.2b]\n' 'a\tb' 'abcd'
printf '%s %s\n' 'a\nb' '%d'
printf '100%%\n'
