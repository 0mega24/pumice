((1)) && echo yes; ((0)) || echo no; ((x = 3 > 2)); echo $? $x; (( )); echo $?
(( y = (x + 1) * 2, y++ )); echo $y; ((y -= 9)); echo $?
((1 +)) 2>&-; echo $?; ((1 / 0)) 2>&-; echo $?; readonly r=1; ((r = 2)) 2>&-; echo $?
((y = $(echo 4) + `echo 5` + ${x} + $x)) > /dev/null; echo $y
((
y < 100 && y > 1
)) && echo lines
f() ((x > $1)); f 0 && echo f; f 9 || echo f9
if ((x << 2 >= 8)); then echo shift; fi; ! ((x)) || echo not
while ((x--)); do echo w$x; done; until ((x++ > 1)); do :; done; echo $x
# Nested subshells: no matching `))` follows.
((echo a); (echo b)); ((echo c) | cat)
((echo d; echo e) ); ( (echo f))
((echo 1
echo 2) | (cat; echo 3)
)
# `for ((`.
for ((i = 0; i < 3; i++)); do ((i == 1)) && continue; echo $i; done; echo "$? $i"
for ((i = 0, j = 9; i < j; i += 3, j--)) do echo $i $j; done
for (( ; ; )); do ((i++ > 12)) && break; done; echo $? $i
for ((i = 0; i < 2; i++))
do
  for ((k = 0; ; k++)) { ((k == 2)) && continue 2; echo $i$k; }
done > /dev/null; echo $i
for ((i = 3; i; i--)); do false; done; echo $?
for ((i = 1 +; i; i--)); do echo not here; done 2>&-; echo $?
for ((i = 0; i < 1 +; i++)); do echo not here; done 2>&-; echo $?
for ((i = 0; i < 1; i = 1 +)); do echo body; done 2>&-; echo $?
for ((i = 0; i < 2; i++)); do cat; done <<END
$((i = 40))
END
# `let`: each operand is one expression.
let a=1 b=a+2 'c = b * 3'; echo $? $a $b $c; let 1 0; echo $?; let 2>&-; echo $?
let 'd = 1 +' e=5 2>&-; echo $? ${e-unset}; let d[2]=4 d[2]++; echo "${d[@]}"; let -- 1; echo $?
# `set -e` and `set -u`.
(set -e; ((0)) || echo tested; ((0)); echo not here); echo $?
(set -e; let 0; echo not here); echo $?
(set -u; ((nosuch)); echo not here) 2>&-; [ $? -ne 0 ] && echo unset
# Quotes and substitutions hide a `)` from the search for `))`.
a() { echo EXEC; }; (( a = ")" )) 2>&-; echo $?; (( a = ')' )) 2>&-; echo $?; (( a = \) )) 2>&-; echo $?
(( a = $(echo ")" | tr -d ")"; echo 4) )); echo $? $a; (( a = `echo ')' | tr -d ')'`3 )); echo $? $a
((a = "$(echo ")" >/dev/null; echo 5)")); echo $a; ((a = ${a:+$(echo "(" >/dev/null; echo 6)})); echo $a
echo $(( $(echo ')' | tr -d ')') + 1 )); a=1; echo $(( ${a#(} + ${a:-)} ))
# A `;` in quotes or a substitution does not end a part of `for ((`.
for ((i=$(echo 0; :); i<1; i++)); do echo ok; done; for ((i=`echo 0; :`; i<1; i++)); do echo ok; done
for ((i=0; i<$(echo "1;" | tr -d ";"); i++, ${x:+;} 1)); do echo ok; done; echo $i
# An array literal as the operand of `let` is an expression in parentheses.
let x=( 1 ); echo "$? $x"; let x=( 1 + 2 ) y=x*2; echo $x $y; let x+=( 4 ); echo $x; k=3; let x=( $k ); echo $x
let x=( "2 * 3" ) z=1; echo $x $z; let x=() 2>&-; echo $? $x; let x=(1 2) 2>&-; echo $? $x; let x=( 0 ); echo $?
y='1 + 2'; let x=$y 2>&-; echo $? $x
((a = $(printf '\' > /dev/null; printf '(' > /dev/null; echo "it's" '"' > /dev/null; echo 7))); echo $a
((a = ${a:+"$(echo ")" > /dev/null; echo 8)"})); echo $a; ((echo { ; echo \( ) | cat); ((a = ${#a} + 2#1 + $#)); echo $a
