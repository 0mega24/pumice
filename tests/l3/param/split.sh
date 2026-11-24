s="a,b,,c"
printf '[%s]' ${(s:,:)s}; echo
printf '[%s]' "${(s:,:)s}"; echo
printf '[%s]' "${(@s:,:)s}"; echo
n='l1
l2

l3'
printf '[%s]' ${(f)n}; echo
a=(1 2 3)
printf '[%s]' ${(s:,:)a}; echo
