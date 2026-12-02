# Characters, not bytes: length, slices, patterns and case change work on UTF-8 characters; a byte
# that is not valid UTF-8 is one character (bash).
v=$'éab'; echo ${#v} "${v:1:1}|${v:0:1}|${v: -1}"
case $'é' in ?) echo q ;; *) echo noq ;; esac
case $'é' in ??) echo two ;; *) echo notwo ;; esac
[[ $'é' == ? ]] && echo dq; [[ $'é' == [$'é'] ]] && echo set; [[ $'é' == [a-z] ]] || echo nr
[[ $'é' == [!a-z] ]] && echo neg; [[ $'é' == [$'à'-$'ÿ'] ]] && echo range
echo "${v#?}|${v%?}|${v##?}|${v/?/X}|${v//?/X}|${v/#?/X}|${v/%?/X}"
echo "${v^}|${v^^}|${v^^[$'é']}|${v,,}"; w=$'ÉAB'; echo "${w,}|${w,,}"
x=$'a\377b'; echo ${#x} "${x//?/_}" "${x:1:1}" | od -An -c
y=$'\U0001f600z'; echo ${#y} "${y#?}" "${y:1}"
# Globs.
d=$(mktemp -d); touch "$d/$(printf '\303\251')" "$d/ab"; cd "$d"; echo ? ?? [!a]*; cd /; rm -r "$d"
# The C and POSIX locales count bytes; LC_ALL, then LC_CTYPE, then LANG names the locale.
c=$'\u00e9'; LC_ALL=C; echo ${#c}; case $c in ?) echo one ;; ??) echo two ;; esac
LC_ALL=POSIX; echo ${#c}; LC_ALL=; LANG=C; echo ${#c}; LC_CTYPE=C.UTF-8; echo ${#c}; LC_CTYPE= LANG= LC_ALL=C.UTF-8
(LC_ALL=C; echo ${#c}); echo ${#c}; LC_ALL=C echo ${#c}; f() { local LC_ALL=C; echo ${#c}; }; f; echo ${#c}
# `declare -g` in a function with a local of the same name: the flag follows the visible value.
LC_ALL=C.UTF-8; v=$'é'; f() { local LC_ALL=C; declare -g LC_ALL=C.UTF-8; echo "$LC_ALL:${#v}"; }; f
# With none of the three set or not empty, the locale is C.
LC_ALL=; LC_CTYPE=; LANG=; echo ${#v}; LC_ALL=C.UTF-8
# A cut of a byte inside a character removes the byte; a wildcard does not cut inside.
p=$'\303'; echo "${v#$p}" | od -An -tx1; p=$'\251'; echo "${v%$p}" | od -An -tx1; echo "${v#?}|${v%?}|"
