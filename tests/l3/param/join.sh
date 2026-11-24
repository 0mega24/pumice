a=(1 2 3)
echo ${(j:,:)a}
echo "${(j:, :)a}"
echo ${(j[, ])a} ${(j<->)a} ${(j{=})a} ${(j(+))a}
printf '[%s]' ${(j::)a}; echo
printf '[%s]' "${(F)a}"; echo
b=("x y" z)
printf '[%s]' ${(j:,:)b}; echo
