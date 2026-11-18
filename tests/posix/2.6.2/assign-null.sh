# XCU 2.6.2: ${v=w} assigns when v is unset; ${v:=w} also when v is null.
x=
echo "[${x=w}][$x]"
echo "[${x:=w}][$x]"
unset y
echo ${y=a b} "$y"
set -- ${z:=c d}
echo $# "$z"
