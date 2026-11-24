typeset -A h
h[a]=1
h[b]=2
printf '[%s]' ${(k)h} | tr ']' '\n' | sort | tr -d '\n'; echo
printf '[%s]' ${(v)h} | tr ']' '\n' | sort | tr -d '\n'; echo
printf '[%s]' ${(kv)h}; echo
