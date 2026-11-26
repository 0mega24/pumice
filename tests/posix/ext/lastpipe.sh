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
# `pipefail` counts as it is when the pipeline starts.
false | set -o pipefail; echo $?
false | set +o pipefail; echo $?
# `exit`, `return` and a `set -e` failure in the last command leave the other commands running.
# A fifo holds each of them: a shell that waits for it never ends.
mkfifo go1 go2 go3 go4 go5 go6 back p
(read l <go1 | exit 7); echo $?; echo >go1
(read l <go2 | exit 7; echo no); echo $?; echo >go2
f() { { read l <go3; echo ran >back; } | return 7; }; f; echo $?; echo >go3; read l <back; echo $l
(set -e; read l <go4 | false; echo no); echo $?; echo >go4
# `break`, `continue` and a failure that `set -e` does not test at once wait for them.
for i in 1 2; do { sleep 0.05; : >w$i; } | continue; done; echo w?
for i in 3; do { sleep 0.05; : >w$i; } | break; done; echo w?
(set -e; { sleep 0.05; : >w4; } | { false && true; }; echo no); echo $? w4*
(set -e; { sleep 0.05; : >w5; } | false || echo caught w5*)
# A trapped signal runs its action while `read` waits, with the status from before.
trap 'echo "trap $?"' USR1
false || { sleep 0.05; kill -s USR1 $$; sleep 0.05; echo z; } | read x; echo "$? $x"
trap 'return 9' USR1
f() { { sleep 0.05; kill -s USR1 $$; read l <go5; } | read x; echo no; }
{ f; echo $?; read y; echo $y; } <in; echo >go5
# The same without `lastpipe`: the `read` of the script.
{ sleep 0.05; kill -s USR1 $$; read l <go6; } >p &
g() { read x <p; echo no; }; g; echo $?; echo >go6
trap - USR1
trap 'echo "trap $x"' EXIT
echo last | { read x; exit 3; }
echo no
