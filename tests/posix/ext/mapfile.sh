# `mapfile` and `readarray` (bash): lines of standard input in an array.
s() { echo "$? ${#a[@]}"; printf '<%s>' "${a[@]}"; echo; }
printf 'x\ny\nz\n' >f
mapfile -t a <f; s
mapfile a <f; s
printf 'x\ny' >g; mapfile a <g; s
a=(1 2 3 4 5); mapfile -t -n 1 -s 1 a <f; s
mapfile -t -n 0 a <f; s
mapfile -t -s 9 a <f; s
{ mapfile -t -n1 a; cat; } <f; s
printf 'a b\nc\n' | { mapfile -t -n 1 a; s; cat; }
printf 'p:q::r' >d; mapfile -t -d : a <d; s
mapfile -d: a <d; s
printf 'a\0b c\0' >z; mapfile -t -d '' a <z; s
printf 'a\0b\nc\n' >z; mapfile -t a <z; s
a=(q); mapfile a </dev/null; s
mapfile <f; printf '<%s>' "${MAPFILE[@]}"; echo
exec 3<f; mapfile -t -u 3 -s 2 a; s; exec 3<&-
printf 'p\n' | { mapfile -tn1 a; s; }
readarray -t -- a <f; s
f() { local a; mapfile -t a <f; echo "${a[1]}"; }; a=(g); f; s
a=str; mapfile -t a b <f; s
a=(k)
for bad in '-u 9' '-u x' '-n x' '-n -1' '-s -1'; do mapfile $bad a <f 2>/dev/null; s; done
mapfile 1bad <f 2>/dev/null; echo $?
declare -A h; mapfile h <f 2>/dev/null; echo $?
mapfile -z a 2>/dev/null; echo $?
mapfile -n 2>/dev/null; echo $?
readonly r; mapfile r <f 2>/dev/null; echo $?
# A trapped signal runs its action while `mapfile` waits: the read goes on, or `exit` ends it.
"$SH" -c 'trap "echo trapped" USR1
mapfile -t a < <(echo p; sleep 0.1; kill -s USR1 $$; sleep 0.1; echo q); echo "$? ${a[*]}"'
"$SH" -c 'trap "[ -e late ] && echo late || echo early; exit 9" USR1
mapfile x < <(sleep 0.2; kill -s USR1 $$; sleep 1; : >late); echo no'; echo $?
# A trap that ends the read keeps the complete lines that came before it.
"$SH" -c 'f() { trap "return 9" USR1; mapfile -t x < <(printf "new\npart"; sleep 0.1; kill -s USR1 $$; sleep 0.1); }; f; echo "$? ${x[*]}"'
