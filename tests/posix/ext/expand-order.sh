# The value comes first: the operands see it and can not change it. An unset one evaluates no operand.
p() { printf '<%s>' "$@"; echo; }
v=12345; p "${v//$((v=2))/X}" "$v"
v=12345; p "${v:(v=2):1}" "$v"; v=12345; p "${v:1:(v=2)}" "$v"
v=a2b2; p "${v/%$((v=2))/$((v=3))}" "$v"; v=abc; p "${v^^$(echo b)}" "${v//b/${v:=x}}"
a=(x y z); p "${a[@]:(a[0]=1):2}" "${a[@]}"
a=(x y z); p "${a[1]:$((a[1]=5, 0)):1}"; set -- x y; p "${@:$(($#-1))}"
unset v a; b=(); n() { echo "$1" >&2; echo 0; }
{
    p "${v/$(n PAT)/$(n REP)}" "${v//$(n P)}" "${v:$(n OFF):$(n LEN)}" "${v^^$(n CASE)}" "${v,$(n CASE)}"
    p "${a[@]/$(n PAT)/$(n REP)}" "${b[@]/$(n PAT)/x}" "${b[@]:$(n OFF)}" "${b[*]:0:$(n LEN)}" "${a[1]/$(n P)/x}" "${b[1]:$(n O)}"
    set --; p "${@/$(n PAT)/x}" "${*/$(n PAT)/x}"; p "${#@}${@:1:2}"; e=; p "${e/$(n EMPTY)/x}" "${e:$(n EMPTY)}"
} 2>&1
for e in '${v/$(n PAT)/x}' '${v:$(n O)}' '${v^$(n C)}' '${a[1]//$(n P)/x}' '${b[0]:$(n O):1}' '${v//"$(n P)"/"$(n R)"}'; do
    (set -u; eval "p $e"; echo not here) 2>&1 | sed 's,.*line [0-9]*: ,,;s,: .*,,;s,\[.*\],,'
done
x=abc; a=(x y z); set -- 1 2
p "${x:9:1/0}" "${x: -9:1/0}" "${a[@]:99:-1}" "${a[@]:99:1/0}" "${a[@]: -9:1/0}" "${a[1]:5:1/0}" "${@:9:-1}" "${@:9:1/0}" "${*:99:-5}" 2>&1
for e in '${x:3:1/0}' '${x:2:-2}' '${a[@]:1:-1}' '${@:1:-1}' '${a[@]:3:-1}' '${x:3:-1}' '${@:3:-1}' '${@:2:-1}'; do (eval "p \"$e\""; echo here) >/dev/null 2>&1 && echo ok || echo err; done
# An end before the start of the text is an error, also from 0.
v=abc; echo "<${v:0:-3}>"; (echo "${v:0:-4}"; echo not here) 2>/dev/null || echo before the start
