# An integer of `printf` out of range gives the limit, a message and status 1, as in bash.
for a in 99999999999999999999 -99999999999999999999 9223372036854775808 -9223372036854775809 \
    9223372036854775807 -9223372036854775808 18446744073709551615 18446744073709551616 \
    -18446744073709551615 -18446744073709551616; do
    for f in %d %i %u %o %x %X; do
        out=$(printf "$f" "$a" 2>/dev/null); echo "$a $f $? $out"
    done
    m=$(printf %d "$a" 2>&1 >/dev/null); echo "d: ${m#*printf: }"
    m=$(printf %u "$a" 2>&1 >/dev/null); echo "u: ${m#*printf: }"
done
printf '%d\n' 0xffffffffffffffffff 02000000000000000000000 2>/dev/null; echo $?
printf -v v %d 99999999999999999999 2>/dev/null; echo "$? $v"
# A width or precision from an argument that is no C `int` gives the message and is not used.
for a in 99999999999999999999 -99999999999999999999 3000000000; do
    printf '[%*d]' $a 1 2>/dev/null; echo " $?"
    printf '[%.*s]' $a abc 2>/dev/null; echo " $?"
    m=$(printf '%*d' $a 1 2>&1 >/dev/null); echo "${m#*printf: }"
done
