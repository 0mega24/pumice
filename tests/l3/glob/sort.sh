# Sort and range qualifiers. The files have fixed times and sizes.
printf 'xxx' >a; printf 'x' >b; printf 'xx' >c; printf 'xxxx' >d
touch -d 2020-01-02 a
touch -d 2020-01-04 b
touch -d 2020-01-01 c
touch -d 2020-01-03 d
echo *(on)
echo *(On)
echo *(om)
echo *(Om)
echo *(oL)
echo *(OL)
echo *(.om[1])
echo *(om[1,2])
echo *(om[-1])
echo *(oL[2,3])
echo *(on[9])
echo *(.oL[-2,-1])
