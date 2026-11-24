x=abc; printf '<%s>' ${(s::)x}; echo
printf '<%s>' ${(k)x} ${(kv)x}; echo
a=(1 2 3); printf '<%s>' ${(k)a} ${(kv)a}; echo
echo ${(U)#a}
w='"a\qb"'; print -r -- ${(Q)w}
y='a b'; print -r -- ${(Qq)y} ${(qQ)y}
