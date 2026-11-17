# XCU 2.2.4: each escape of a dollar-single-quotes word.
printf '%s|' $'\"' $'\'' $'\\' $'\a' $'\b' $'\e' $'\f' $'\n' $'\r' $'\t' $'\v' | od -An -c
printf '%s|' $'\cA' $'\c[' $'\x41' $'\x4g' $'\x414' $'\101' $'\1011' $'\0071' | od -An -c
