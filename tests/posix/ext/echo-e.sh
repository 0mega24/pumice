# `echo -e`, `-E` and the joined forms are options (0035). The output is that of bash.
echo -e 'a\tb'
echo -e
echo -ne 'x\n'; echo
echo -en 'y\n'
echo -E 'c\td'
echo -eE 'e\tf'
echo -Ee 'g\th'
echo -n -e 'i\n'
echo -e -n 'j'; echo
echo -E -n k; echo
echo -x
echo -e -x
export LC_ALL=C.UTF-8
echo -e '\e[31mred\e[0m\E[1m' | od -An -tx1
echo -e '\x41\x4a\x4g\xg' | od -An -tx1
echo -e '\u00e9\u20ac\U0001F600\u\U12' | od -An -tx1
echo -e '\a\b\f\v\r\n\t\\' | od -An -tx1
echo -e '\0101\01\0\101\q' | od -An -tx1
echo -e 'a\cb' | od -An -tx1
