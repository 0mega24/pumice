# In posix mode a command that starts with `((` is a nested subshell. The output is that of dash.
(set -o posix) 2>&- && set -o posix
((echo hi)); echo $?; ((echo a); echo b); ((((echo deep)))); (( 1+1 )) 2>&-; echo $?
((echo out; echo err >&2)) 2>&1 > f | cat; cat f; ((cat; echo $?)) < f >> f2 && cat f2; ((echo no)) < nosuch 2>&-; echo $?
((echo c)) \
  > f; cat f; ((echo d\
e)); (\
(echo f) \
); ((echo 'g\
h'
echo "x)" ")" # it's )
)) | cat
x=1; ((x=2)); echo $x; ((exit 3)); echo $?; ((true)) && echo and; if ((false)); then :; else echo else; fi; ! ((true)); echo $?
f() ((echo "f $1"; return 4; echo not)); f 1; echo $?; i=5; while ((test $i -gt 3)); do i=$((i - 1)); done; echo $i
for j in 1 2; do ((echo $j; break)); done; ((cat <<END
doc
END
)); ((echo bg))& wait; (((exit 5) || echo or) ); y=$( ((echo sub)) ); echo $y; echo $((1 + 1))
(eval '((echo e'; echo not) 2>&-; echo $?; (eval 'for ((i=0;;)) do :; done'; echo not) 2>&-; echo $?
(set -e; ((false)); echo not); echo $?
trap 'echo exit' EXIT; ((echo last))
