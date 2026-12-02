cat <(echo a) <(echo b); false; cat <(exit 3); echo $?
f() { cat "$1"; cat <(cat "$1"); }; f <(echo x)
while read l; do echo "l=$l"; done < <(printf '1\n2\n')
exec 3< <(echo three); cat <&3; exec 3<&-
for p in <(echo p); do cat $p; done
read x < <(echo y); echo "$x" "<(x)" '>(x)'
x=$(cat <(echo in)); echo "$x"
{ cat <(echo g); }; (cat <(echo s)); cat <(echo bg) & wait
case <(:) in /dev/fd/*) echo fd;; esac; case a<(:) in a/dev/fd/*) echo fd;; esac
cat <(cat <<E
doc
E
) <(for i in 1 2; do echo $i; done | tr 1 x)
v=1; cat <(v=2; echo $v); echo $v
# The name is closed after its command, and its process does not change the status.
p=$(echo <(:)); x=<(:); [ -e "$x" ] || echo closed
true <(false); echo $?
# More names than descriptors, if they were not closed; the processes are reaped.
(ulimit -n 130; i=0; while [ $i -lt 100 ]; do : <(:); i=$((i + 1)); done; echo $i)
sleep 0.2; :; c=$(ps -o stat= --ppid $$ 2>/dev/null | grep -c Z); echo "$c"
# Output: the process reads what the command writes, up to its end.
d=${TMP:-/tmp}; mkfifo "$d/done"
seq 3 > >(tac; echo end >"$d/done"); cat "$d/done"
{ echo a; echo b; } > >(tr ab xy; echo end >"$d/done"); cat "$d/done"
echo tee | tee >(cat >"$d/out"; echo end >"$d/done") >/dev/null; cat "$d/done" "$d/out"
f() { echo err >&2; } ; f 2> >(tr e E; echo end >"$d/done"); cat "$d/done"
# Digits before it are text of the word, not the number of a redirection.
set -- 2<(:) 3>(:); echo $# "${1%%/*}" "${2%%/*}"
# In the unquoted word of a parameter operator, quoted it stays text.
x=; cat ${x:-<(printf ok)}; echo; echo "${x:-<(printf ok)}"; echo ${x:-a<b}
