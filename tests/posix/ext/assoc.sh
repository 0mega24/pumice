p() { printf '<%s>' "$@"; echo; }
declare -A m=([x]=1 ["a b"]='2 3')
k=x; m[$k$k]=4; m['q]']=5; m[x]+=0
p "${m[x]}" "${m["a b"]}" "${m[$k$k]}" "${m['q]']}" "${m[no]-unset}" ${#m[@]} ${#m[a b]}
p "${!m[@]}"; p "${m[@]}"; p ${!m[*]}
m+=([new]=n [x]=9); p "${m[@]}"
unset 'm[new]' 'm[$k]' 'm["a b"]'; p "${!m[@]}"
m=s; p "$m" "${m[0]}"
m=(no key); echo $?
m=([only]=1); p "${!m[@]}"
eval 'declare -a m'; echo $?
# An associative key is not empty.
declare -A em=([k]=v); echo "[${em[""]}]"; unset 'em[""]'; echo $?; declare em[""]=x; echo $?
(em[""]=x; echo not here); (em=([""]=x); echo not here); (em[$nosuch]=x; echo not here)
echo "${!em[@]}"
