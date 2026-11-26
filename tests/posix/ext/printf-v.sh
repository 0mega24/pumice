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
for v in '' a 'a b' "it's" '*?[x]' '~a' 'a~' 'a=b' '#a' '$x' '`' '\' '"' ';&|<>()' '{a}' '^' : % - @ + '[' ']' '}'; do printf '<%q>\n' "$v"; done
printf '[%10q]\n' 'a b'; printf '[%-10q]\n' 'a b'; printf '[%.2q]\n' 'a b'; printf '[%.0q]\n' 'a b'; printf '[%6.3q]\n' abcdef
printf '[%q]\n'; printf '[%3q]\n' ''; printf '[%.1q]\n' ''
printf -v x '%q|%q' 'a b' ''; echo "$x"; eval "set -- ${x%|*}"; echo "$# $1"
# `a[@]` and `a[*]` are no element of an indexed array: status 1, and the script goes on.
for name in 'a[@]' 'a[*]' 's[@]'; do if printf -v "$name" x; then echo yes; else echo "no $?"; fi; done
echo "survived ${a[0]}"
printf -v 'm[@]' at; echo "$? ${m[@]}" | grep -c at
# Each `-v` name is checked when it is read; only the last one gets the value.
unset x; printf -v invalid-name -v x hi; echo "$? ${x-unset}"
printf -v x -v 1y hi; echo "$? ${x-unset}"
printf -v 'a[@]' -v x hi; echo "$? $x"
printf -v 1x; echo $?
# `%q` of control characters gives the text back through `eval`.
v=$(printf 'a\tb\nc\001 d\047e\177'); eval "r=$(printf %q "$v")"; [ "$r" = "$v" ] && echo same
