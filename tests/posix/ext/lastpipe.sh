# `shopt -s lastpipe` (bash): the last command of a pipeline runs in the shell, with job control
# off.
x= y=
echo a b | read x y; echo "[$x $y]"
shopt -s lastpipe; echo $?
shopt -p lastpipe
echo a b | read x y; echo "[$x $y]"
printf '1\n2\n' | mapfile -t a; echo "${#a[@]} ${a[*]}"
n=0; printf 'p\nq\n' | while read l; do n=$((n+1)); last=$l; done; echo "$n $last"
true | false; echo $?
false | true; echo $?
! true | false; echo $?
set -o pipefail; false | true; echo $?; set +o pipefail
yes | read x; echo "$x $?"
# Descriptor 0 comes back, also after an error or a change of control flow.
printf '1\n2\n3\n4\n5\n' >in
{
    echo a | read x; read y; echo "$x $y"
    echo | read x <missing || echo failed; read y; echo $y
    f() { echo | return 5; echo no; }
    f; echo $?; read y; echo $y
    for i in 1 2; do echo | break; echo no; done; read y; echo $i $y
    for i in 1 2; do echo | continue; echo no; done; read y; echo $i $y
} <in 2>/dev/null
# A closed descriptor 0 stays closed.
(exec <&-; echo c | read x; echo "$x $?"; read y 2>/dev/null; echo $?)
(set -e; true | false; echo no); echo $?
# Job control keeps the old behavior.
x=old; set -m; echo m | read x; echo "[$x]"; set +m
echo m | read x; echo "[$x]"
shopt -u lastpipe; echo z | read x; echo "[$x]"
shopt -s lastpipe
trap 'echo "trap $x"' EXIT
echo last | { read x; exit 3; }
echo no
