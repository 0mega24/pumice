x='1  2' HOME=/h
cat <<<word; cat <<<{a,b}; cat <<< "a  b"; cat <<<$x; cat <<<$(echo hi); cat <<<~; cat <<<*; cat <<<""; cat <<<'a
b'
cat 3<<<three <&3; read a b <<<"p q"; echo "$b"
while read l; do echo "<$l>"; done <<<"$x"
cat <<<first <<<second; cat <<A <<<here
doc
A
cat <<<${x/1/one}; tr a b <<<aaa | cat; f() { cat; } <<<func; f
IFS=:; set -- 'a b' c; a=(x y); cat <<<"$@"; cat <<<"${a[@]}"; cat <<<"$*"; cat <<<$@; cat <<<"${a[*]}"
