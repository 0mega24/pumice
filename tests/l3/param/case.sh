x="Ab c"
echo ${(U)x} ${(L)x}
a=(ab Cd)
echo ${(U)a} "${(L)a}"
printf '[%s]' "${(@U)a}"; echo
echo ${(Uj:-:)a}
