# XCU printf: the integer conversions, flags, width and precision.
PATH=/nonexistent
printf '%d|%i|%o|%u|%x|%X\n' 42 -42 8 7 255 255
printf '%5d|%-5d|%05d|%+d|% d|%+5d\n' 42 42 42 42 42 42
printf '%.3d|%8.3d|%-8.3d|%08.3d|%.0d|\n' 5 5 5 5 0
printf '%#o|%#x|%#X|%#x|%#o\n' 8 255 255 0 0
printf '%u\n' -1
printf '%x\n' -1
printf '%d|%d|%d\n' 0x10 010 -0x10
printf '%d\n' 9223372036854775807
printf '%d\n' "'a" '"b'
printf '%d\n' "'"
printf '%*d|%-*d|%.*d\n' 4 7 4 7 3 7
printf '%*d|\n' -4 7
