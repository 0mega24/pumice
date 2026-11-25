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
echo -x
echo -e -x
