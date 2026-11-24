x='a b$c;d'
echo ${(q)x}
e=
echo "[${(q)e}]"
y="'a b'"
echo ${(Q)y}
z='"a b"c\ d'
echo ${(Q)z}
a=('a b' c)
echo ${(q)a}
echo ${(qj: :)a}
