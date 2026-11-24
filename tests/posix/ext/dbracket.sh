t() { [[ $1 ]]; echo $?; }
t x; t ''; t '-f'; [[ -n x && -z '' || -z x ]]; echo $?; [[ ! -n '' ]]; echo $?
[[ ! (a == b || ! c == c) && (d != e) ]]; echo $?; [[ '' ]] || [[ a ]]; echo $?
[[ -z x || -n x && -z x ]]; echo $?; [[ ! -z x && ! '' ]]; echo $?
# No splitting and no pathname expansion; the right side of `==` is a pattern.
v='a  b' p='a*' e=; cd "$TMP" && : > abc
[[ $v == 'a  b' ]]; echo $?; [[ $v == $p ]]; echo $?; [[ $v == "$p" ]]; echo $?; [[ $e == $e ]]; echo $?
[[ abc = a?[a-c] ]]; echo $?; [[ abc != a* ]]; echo $?; [[ '*' == \* ]]; echo $?; [[ a == \* ]]; echo $?
[[ * == '*' ]]; echo $?; [[ a'*'c == a"*"* ]]; echo $?; [[ ~ == "$HOME" ]]; echo $?
[[ b > a ]]; echo $?; [[ a<b ]]; echo $?; [[ B < a ]]; echo $?; [[ 10 < 9 ]]; echo $?; [ -e 9 ]; echo $?
# The numeric operators are arithmetic.
i=3; [[ i -eq 1+2 ]]; echo $?; [[ 0x10 -gt 017 ]]; echo $?; [[ $e -eq 0 ]]; echo $?; a=(5 6)
[[ a[1] -ge 6 && a -lt 6 && 2 -ne 3 && 2 -le 2 ]]; echo $?; [[ 1+ -eq 1 ]] 2>&-; echo $?
# Newlines, redirections and an operand that looks like an operator.
[[ a == a
  && b == b ||
  c == d
]]; echo $?
[[
  ( a == a
  ) ]]; echo $?
[[ $(echo out; echo err >&2) == out ]] 2> err; echo $? $(cat err)
# A backslash from an expansion does not take a quoted pattern byte.
r='\' s='\\'; [[ '(' == $r'(' ]]; echo $?; [[ '\(' == $r'(' ]]; echo $?; [[ a == $r'a' ]]; echo $?; [[ '\a' == $r'a' ]]; echo $?
[[ '\*' == $r'*' && '*' != $r'*' && '\*' == $s'*' && '*' == ${r}* && '\' == $r ]]; echo $?
for c in a Z 0 _ - . , : = '~' / '(' ')' '*' '?' '[' ']' '|' '&' '!' + @ '^' '$' ' ' '{' '}' '<' '>' '#' % '"' "'" '\' ';'; do
  [[ $c == $r"$c" ]]; printf $?
done; echo
# `$@` and `${a[@]}` join with a space, `$*` and `${a[*]}` with the first byte of IFS.
set -- a b; c=(a b); IFS=:
[[ "$@" == 'a b' && $@ == 'a b' && 'a b' == "$@" && 'a b' =~ ^"$@"$ && x"$@"y == 'xa by' && -n $@ ]]; echo $?
[[ "${c[@]}" == 'a b' && ${c[@]} == 'a b' && ${no-"$@"} == 'a b' ]]; echo $?
[[ "$*" == a:b && $* == a:b && "${c[*]}" == a:b && ${c[*]} == a:b ]]; echo $?
IFS=; [[ "$@" == 'a b' && "$*" == ab ]]; echo $?
[[ = ]]; echo $?; [[ == == == ]]; echo $?; [[ -f == -f ]] 2>&-; [[ ! == ! ]] 2>&-
