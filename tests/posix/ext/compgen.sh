# What `compgen` and `complete` keep and give in edge cases, recorded from bash.
exec 2>/dev/null
f() { COMPREPLY=('a b' "it's" '"' '' $'q\nr' -n '*' '$x' 'b\c'); }
compgen -F f; echo $?
f() { COMPREPLY=(x); return 3; }
compgen -F f; echo $?
f() { COMPREPLY=(x); return 124; }
compgen -F f; echo $?
(f() { exit 5; }; compgen -F f; echo no); echo $?
(set -e; f() { false; echo reached; }; compgen -F f; echo end); echo $?
(set -e; f() { COMPREPLY=(x); return 3; }; compgen -F f; echo end); echo $?
(set -e; compgen -W '$(false) a'; compgen -W ''; echo end); echo $?
f() { read -r x; COMPREPLY=("got $x"); }
echo line | compgen -F f
f() { IFS=:; COMPREPLY=(a:b "a b"); }
(compgen -F f; echo "[$IFS]")
f() { unset COMP_WORDS COMP_CWORD COMP_LINE COMP_POINT; COMPREPLY=x; }
compgen -F f
g() { COMPREPLY=($(compgen -W 'one two' o)); }
compgen -F g
f() { COMPREPLY=($(compgen -F g) "$1" "$2"); }
compgen -F f word
f() { compopt -o nospace; echo $?; }
compgen -F f; echo $?
compgen -F nofunction; echo $?
echo "${COMP_WORDS-unset} ${COMP_CWORD-unset} ${COMP_LINE-unset} ${COMP_POINT-unset} ${COMPREPLY-unset}"
compgen -W '$(echo run >>log; echo a b)' a; cat log
v=val; compgen -W "\"a b\" c\\ d \$v* {x,y}{1,2} 'q  r'"
x() { compgen -W 'a $1 $@'; }; x 'p q' r
(IFS=:; compgen -W 'a::b: c')
compgen -W 'b a a'
compgen -W 'ab -x' -- -
compgen -W ''; echo $?
compgen -W 'aa ab' -X 'a*' a; echo $?
compgen -W 'aa ab' -X '!*b' -P '<' -S '>' a
compgen -W 'aa ab' -X '!a&' a
compgen -W 'a* ab' -X '&' 'a*'
compgen -C 'printf "a\nb c\n\nd\n"; :'; echo $?
compgen -Wx -bc evalx; echo $?
for o in '-o nope' '-A nope' -Z -W '-o'; do compgen $o; echo $?; done
complete -W 'it is' a
complete -o nospace -o default -P 'p q' -S '' -X '*' -A file -A user -d -A shopt -C 'cmd a' -F f b
complete -W x -- -c; complete d; complete -F f -D; complete -F f -E; complete -F f -I
complete -F f -F g f
for n in a b -c d f -D -E -I; do case $n in -c) complete -p -- -c ;; *) complete -p $n ;; esac; done
complete -p nope; echo $?
complete -F f; echo $?
compopt -o nospace +o default b; complete -p b; compopt -o nospace nope; echo $?
compopt -o nospace; echo $?; compopt -o nope; echo $?
(complete -r; complete; echo sub)
complete -r a nope; echo $?; complete -p a; echo $?
complete -r -D; complete -p -D; echo $?
# Bytes that are not UTF-8 stay in the words of -W and in file names.
compgen -W $'a\377 b' | od -An -c; : > "$(printf 'z\377')"; compgen -f z | od -An -c; compgen -d z; echo $?
# A real private-use character is not a byte, and an IFS byte that is not UTF-8 splits.
compgen -W $'\U0010ff80 a\U0010ffff' | od -An -tx1; IFS=$'\377'; compgen -W $'a\377b' | od -An -c; IFS=' '
