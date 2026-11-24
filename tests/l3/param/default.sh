unset x; printf '<%s>\n' ${(U)x:-abc} ${(U)y:=def}
echo $y
