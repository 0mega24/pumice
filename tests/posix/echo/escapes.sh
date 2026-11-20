# dash echo: backslash escapes always work.
PATH=/nonexistent
echo 'a\tb\\c'
echo 'a\nb'
echo 'oct\0101\0102\101\1'
echo 'a\qb\'
echo 'a\c' b
echo 'x\cy'; echo z
echo -n 'a\n'
