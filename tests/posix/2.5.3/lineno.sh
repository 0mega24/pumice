# XCU 2.5.3: LINENO is the line number of the current command, from 1.
sh=$(readlink /proc/$$/exe)
printf 'echo $LINENO\necho $LINENO\n\necho $LINENO\n' | "$sh"
"$sh" -c 'echo $LINENO
echo $LINENO'
printf ': $(echo a\n)\necho $LINENO\n' | "$sh"
