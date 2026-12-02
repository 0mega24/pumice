# The `@` operators of bash: `${v@Q}` and the others.
p() { printf '<%s>' "$@"; printf '\n'; }
v="a b" q="it's" n=$'x\ny' e=
p "${v@Q}" "${q@Q}" "${n@Q}" "${e@Q}" "${nope@Q}"
t='a\tb\\c\x41'
p "${t@E}"
p "${v@U}" "${v@u}" "${v@L}" "${q@U}"
x=1; declare -x ex=2; declare -r ro=3; declare -i num=4; a=(p 'q r'); declare -A m=([k]='v w')
p "${x@a}" "${ex@a}" "${ro@a}" "${num@a}" "${a@a}" "${m[k]@a}" "${nope@a}"
p "${x@A}" "${ex@A}" "${q@A}" "${a@A}"
p "${a[@]@Q}"; p "${a[@]@U}"; p "${a[*]@Q}"
p "${a[@]@K}"; p "${a[@]@k}"; p "${m[@]@k}"; p "${v@K}"
set -- 'a b' c; p "${@@Q}"; p "${1@Q}"
(p "${v@Z}"; printf 'not here\n') 2>/dev/null || printf 'bad operator\n'
