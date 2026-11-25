# `read -a name` splits into an array that it empties first (0035). The output is that of bash.
echo 'a b  c' | { read -a arr; echo "${#arr[@]} ${arr[0]}|${arr[2]}"; }
arr=(x y z w); echo 'p q' | { read -a arr; echo "${#arr[@]}"; }
echo 'a,b,c' | { IFS=, read -a arr; echo "${#arr[@]} ${arr[2]}"; }
echo 'a\ b c' | { read -a arr; echo "${#arr[@]}:${arr[0]}"; }
echo 'a\ b c' | { read -r -a arr; echo "${#arr[@]}:${arr[0]}"; }
printf 'a b;c d;' | { read -d ';' -a arr; echo "${#arr[@]}:${arr[1]}"; }
echo '' | { read -ra arr; echo "${#arr[@]}"; }
declare -A h=([k]=v); echo x | { read -a h 2>/dev/null || echo failed; echo "${h[k]}"; }
