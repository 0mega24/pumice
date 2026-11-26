# `printf -v` writes to a variable; `%q` quotes for input.
printf -v x '%s-%s' a b; echo "$? [$x]"
printf -v 'a[2]' %d 5; echo "$? ${a[2]} ${!a[@]}"
printf -v 'a[1+2]' x; printf -v 'a[-1]' y; echo "${a[@]}"
declare -A m; printf -v 'm[k y]' hi; echo "$? ${m[k y]}"
printf -v a %s zero; echo "${a[0]}"
printf -vx %s, a b c; echo "$? [$x]"
printf -v x -- %s dd; echo "$? [$x]"
printf -v y -v z hi; echo "$? [$y] [$z]"
printf -v x ''; echo "$? [$x]"
printf -v x 'a\0b'; echo "$? [$x] ${#x}"
printf -v x 'ab%bcd' 'q\cz'; echo "$? [$x]"
printf -v x %d abc; echo "$? [$x]"
declare -i n; printf -v n 2+3; echo "$? $n"
f() { local l; printf -v l in; echo $l; }; f; echo "[${l-u}]"
readonly ro=1; printf -v ro hi; echo "$? $ro"
x=kept
for name in 1x 'x y' 'a[' '' 'a[1]b' 'm[]' ; do printf -v "$name" hi; echo $?; done
printf -v 'a[-9]' z; echo "$? $x"
printf -v x; echo "$? $x"
printf -v; echo $?
for v in '' a 'a b' "it's" '*?[x]' '~a' 'a~' 'a=b' '#a' 'a#' '$x' '`' '\' '"' ';&|<>()' '{a}' '^' : % - @ + '[' ']' '}'; do printf '<%q>\n' "$v"; done
printf '[%10q]\n' 'a b'; printf '[%-10q]\n' 'a b'; printf '[%.2q]\n' 'a b'; printf '[%.0q]\n' 'a b'; printf '[%6.3q]\n' abcdef
printf '[%q]\n'; printf '[%3q]\n' ''; printf '[%.1q]\n' ''
printf -v x '%q|%q' 'a b' ''; echo "$x"; eval "set -- ${x%|*}"; echo "$# $1"
