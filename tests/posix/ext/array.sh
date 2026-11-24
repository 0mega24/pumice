p() { printf '<%s>' "$@"; echo; }
# A subscript keeps POSIX text where there is no assignment or `${`.
a=(x y z)
p $a[1] a[1] "$a"
p ${a[ 1 + 1 ]} "${a[-1]}" "${a[$((0))]}" ${#a[2]} ${#a[@]} ${#a[*]}
# Literals: newlines, comments, quotes, splitting, sparse items, `+=`.
v='1 2'
b=( # one
  $v "$v" [5]="$v" # two

  last)
p "${!b[@]}"; p "${b[@]}"
b+=(more); b[1]+=x; b+=0; p "${b[@]}"
s=str; s+=ing; s[2]=c; p "${s[@]}" "${!s[*]}"
e=()
set -- "${e[@]}"; echo $#
set -- "${e[@]#x}"; echo $#
set -- "x${e[@]}"; echo $#
set -- "${e[*]}"; echo $#
set -- "${e[@]:-}"; echo $#
# Operators, `"$*"` with IFS, and field breaks inside a word.
c=(a.c 'b d.c' '')
p "-${c[@]}-" ; p ${c[@]}; p "${c[@]%.c}"; p ${c[*]#a}
p "${c[@]:-none}" "${c[2]:-none}" "${c[9]-unset}" "${c[2]+set}" ${e[@]+no}
p "${e[0]:=new}" "${e[@]}"
(IFS=,; p "${c[*]}" "${!c[*]}"; x="${c[*]}"; p "$x")
# A subscript in quotes, a bracket in it, and a here-document.
i=1; p "${c["$i"]}" "${c[i?0:1]}"
cat <<END
${c[1]} ${#c[@]}
END
# An assignment before a command does not change an array.
c[0]=tmp c=(tmp) true; p "${c[@]}"
# A bad subscript fails the assignment only.
c[-9]=x; echo $?; c=([-9]=x); echo $?; p "${c[-9]}"; unset 'c[-9]'; echo $?
unset 'a[1]' 'a[-1]'; p "${a[@]}"
unset -v b; echo ${b+set}
# A bad subscript in an expansion is as an unset element.
bs=(x); p "${bs[-2]:-fallback}" "${bs[-2]-no}" "${bs[-2]+set}" "${bs[-2]#x}"
(set -u; p "${bs[-2]}"; echo not here)
(p "${#bs[-2]}"; echo not here)
(p "${bs[-2]:=y}"; echo not here); (p "${bs[-2]?msg}"; echo not here); p "${bs[@]}"
set -u; e=(); p "${e[@]}" ${#e[@]}; p "${e[3]}"; echo not here
