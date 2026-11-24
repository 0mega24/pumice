a=(1 2 3)
printf '[%s]' "${(@)a}"; echo
printf '[%s]' "${(U)a}"; echo
printf '[%s]' ${(U)a}; echo
