# `++` and `--`, the comma, `**` and bases.
n=5; echo $((++n)) $((n++)) $n $((--n)) $((n--)) $n $((- --n)) $((--3)) $((n ++)) $((n-- - 1)) $n
echo $((1, 2)) $((x = 1, y = x + 1, y * 3)) $((1 ? 2, 3 : 4)) $((0 ? 1 : n ? 2 : 3))
echo $((2 ** 10)) $((2 ** 3 ** 2)) $((-3 ** 2)) $((2 * 3 ** 2)) $((5 ** 0))
echo $((16#Ff)) $((2#101)) $((36#Z)) $((62#Z)) $((64#@_)) $((10#08 + 1)) $((-8#17))
(echo $((2 ** -1))) 2>&- || echo no; (echo $((2#2))) 2>&- || echo no
(echo $((65#1))) 2>&- || echo no; (echo $((1#0))) 2>&- || echo no; (echo $((8#))) 2>&- || echo no
# A variable whose text is an expression, and the limit of that.
i='1+0' j='i * 3' k=j; echo $((i)) $((k + 1)) $((i * 2)) $((unset1 + 1))
(r=r; echo $((r))) 2>&- || echo deep
(r='r + 1'; echo $((r))) 2>&- || echo deep
e='m = 7'; echo $((e)) $m; b=16#1f; echo $((b))
# Elements as values and as targets; a subscript is evaluated one time.
a=(4 5 6); i=0
echo $((a[1] + a[2])) $((a)) $((a[i++])) $i $((a[-1]++)) $((++a[0])) "${a[@]}" $((a[a[9]+1]))
echo $((a[i++] += 10)) $i "${a[@]}" $((a[7] = 3)) "${!a[@]}" $((new[2] = 1)) "${!new[@]}"
a[i=3, i+1]=z; echo $i "${!a[@]}"; s=8; echo $((s[0])) $((s[1])) $((s[0]++)) $s
echo $((1 || a[i++])) $((0 && (a[0] = 9))) $((1 ? 1 : i++)) $i "${a[0]}"
declare -A m=([x]=2 [y z]=3); x=9 q=x
echo $((m[x])) $((m["x"])) $((m['y z'])) $((m[$q] += 5)) $((m[no]++)) ${m[no]} $((m[new] = 4))
declare -i t; t='a[1] + 2'; echo $t; echo $((a[1]++ + ++a[1])) "$(( "$x" + "1" ))"
# A read of an index before the start is 0.
echo $((a[-99])) 2>&-
echo ${a[1 ? 2 : 0]} ${a[2#10]} "${a[$((i - 2))]}"
# The left value of a compound assignment is read before the right side.
for o in += -= '*=' /= %= '<<=' '>>=' '&=' '^=' '|='; do i=5; eval "echo \$((i $o i++)) \$i"; done
i=1; echo $((i += i++)); echo "$i"; echo $((i = i++)) $i $((i += (i = 5))) $i; a=(5 6); echo $((a[0] += a[0]++)) ${a[0]}
# `$name` and `${name}` expand in the subscript of text that is data, with its quotes removed.
declare -A d=([foo]=7 ['[']=8 [']']=9 ['$x']=6 ['x y']=5 ['"q"']=4 ["it's"]=3); k=foo n=1 b=(5 6) x=foo y='$x' s='$n'
for expr in 'd[$k]' 'd[${k}]' 'd["$k"]' 'd[\foo]' "d['foo']" 'd["x y"]' 'd["]"]' 'd["["]' 'b[$n]' 'b["1"]' 'b[$no]' 'b[$n]+d[$k]'; do echo $((expr)); done
declare -i z='d[$k]'; echo $z; let 'v=d[$k]'; echo $v; let "v=d[$y]"; echo $v; let 'v=d["["]'; echo $v; let 'b[$n]++'; echo ${b[1]}
[[ 'd[$k]' -eq 7 ]]; echo $?; k='$x'; e='d[$k]'; echo $((e))
# A subscript that the shell has expanded is not expanded again.
echo $((d[$y])); ((v = d[$y])); echo $v; (echo $((b[$s]))) 2>&- || echo again; (echo ${b[$s]}) 2>&- || echo again
q='"q"'; ((v = d[$q])); echo $v; q="it's"; ((v = d[$q])); echo $v
# A quote in data is an error; those of the source do nothing.
w='"1"'; ((w)) 2>&-; echo $?; (($w)) 2>&-; echo $?; let 'v="1"' 2>&-; echo $?; [[ '"1"' -eq 1 ]] 2>&-; echo $?
(echo $((w))) 2>&- || echo quote; (echo $(($w))) 2>&- || echo quote; (declare -i t2=$w) 2>&- || echo quote
(("1")); echo $?; ((v="1""2")); echo $v; ((v="1 + "2)); echo $v; w='1 + 2'; ((v = "$w" * 2)); echo $v
(set -u; e='b[$nosuch]'; ((e)); echo not here) 2>&-; [ $? -ne 0 ] && echo unset
