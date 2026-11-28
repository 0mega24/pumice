p() { printf '<%s>' "$?" "${BASH_REMATCH[@]}"; echo; }
[[ foo123bar =~ ([a-z]+)([0-9]+) ]]; p; [[ nope =~ [0-9] ]]; p; [[ ab =~ (x)?(b)|(c) ]]; p
[[ abc =~ b ]]; p; [[ abc =~ ^b ]]; p; [[ '' =~ ^$ ]]; p; [[ abc =~ ^(a(b)c)$ ]]; p
# A quoted part is literal; an unquoted expansion is an expression.
r='^a.c$' q=.; [[ abc =~ $r ]]; p; [[ abc =~ "$r" ]]; p; [[ abc =~ a"$q"c ]]; p; [[ a.c =~ a"$q"c ]]; p
[[ abc =~ a${q}c ]]; p; [[ 'a+b' =~ a\+b ]]; p; [[ aab =~ a'+'b ]]; p; [[ aab =~ a+b ]]; p
[[ 'x[1]' =~ '[1]' ]]; p; [[ '\' =~ ^'\'$ ]]; p; [[ 'a^$|?*(){}' =~ '^$|?*(){}' ]]; p
# Brackets, classes, blanks and operators in parentheses.
[[ 'x y' =~ ^([[:alpha:]]+)[[:space:]]([^ab]) ]]; p; [[ - =~ [a"-"z] ]]; p; [[ '\.' =~ ^[[:punct:]"."]+$ ]]; p
[[ ']' =~ ^[]a]$ ]]; p; [[ ']' =~ ^[^]a]$ ]]; p; [[ '\' =~ ^[[:alpha:]"."]$ ]]; p; [[ '.' =~ ^[[:alpha:]"."]$ ]]; p
[[ 'a b;c' =~ (a b;|x < y) ]]; p; [[ (b =~ a|b) && c =~ (c) ]]; p; [[ ab =~ a(b|c)
]]; p
# A bad expression gives status 2 and keeps the last match.
b='('; [[ a =~ $b ]] 2>&-; p
if [[ a =~ ^(a)$ ]]; then echo "${#BASH_REMATCH[@]} ${BASH_REMATCH[1]}"; fi
# The text of a group is stored as it is, also with attributes on BASH_REMATCH.
declare -i BASH_REMATCH; [[ 'v=7' =~ (.*) ]]; echo "${v-unset}" "${BASH_REMATCH[0]}"; declare -p BASH_REMATCH
# The number of groups is that of the expression: a `(` in brackets or after a backslash is none.
r='[!](x)]'; [[ '!x]' =~ $r ]]; echo $? ${#BASH_REMATCH[@]} ${BASH_REMATCH[1]}; r='[(](x)\([^)(](y)?'; [[ '(x(a' =~ $r ]]; p
[[ '!(x)' =~ [!]"(x)" ]]; p; [[ 'b(x)' =~ [!]"(x)" ]]; p
# A backslash from an expansion does not take a quoted special byte.
r='\'; [[ '(' =~ $r'(' ]] 2>&-; echo $?; [[ '\a' =~ ^$r'.'$ ]]; p; [[ '(' =~ ^$r\($ ]] 2>&-; echo $?
# A NUL ends the text.
[[ $'a\0b' =~ a ]]; echo $?; [[ $'a\0b' =~ ^a$ ]]; echo $?; [[ a =~ ^$'a\0b'$ ]]; echo $?
# A `[` after a backslash from an expansion opens no set, so a quoted byte after it stays literal.
# bash gives status 0 for the first test: it reads the quoted byte as one in a set.
[[ '[ax]' =~ ^${r}[a"."]$ ]]; echo $?; [[ '[a.]' =~ ^${r}[a"."]$ ]]; echo $?
