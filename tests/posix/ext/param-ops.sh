p() { printf '<%s>' "$@"; echo; }
# Replacement: the first, all, the start and the end; the longest match.
v=a/b/c x=/_/ s=xx_xx e=
p ${s/x/y} ${s//x/y} ${s/#x/y} ${s/%x/y} ${s/#_/y} ${s/%_/y} ${s/x} ${s//x} "${s/*_/<}" "${s//x*x/-}" "${s//[x]/ }"
p ${x////c} ${v///c} ${v///} ${v//} ${v/} ${v/\//X} ${v/#/X} ${v/%/X} ${v/#a\//X} ${v/%\/c/X} ${v/"#"a/X} ${v/#//X}
p "${e/*/x}" "${e/#/x}" "${e/%/x}" "${e/x/y}" "${v//*/x}" "${v//?/x}" "${s/nope/y}" "${nope/x/y}"
# Quotes, `&` and expansions in the pattern and the replacement.
q="a'b" g='*' b='a*b}c' r='[&]' r1='[\&]' r2='[\\&]' r3='[\x]'
p "${s/x/'y z'}" "${s/x/"y z"}" ${s/x/"y z"} "${q/\'/X}" "${b//"$g"/-}" "${b//$g/-}" "${b/\}/X}" "${s/x/\n}" ${s/x/\\}
p ${s/_/$r} "${s/_/$r}" ${s/_/"$r"} "${s/_/&&}" "${s/_/\&}" ${s/_/"&"} ${s/_/$r1} ${s/_/$r2} ${s/_/$r3} "${s//xx/<&>}"
HOME=/h t=/h/x; p "${t/~/T}" ${t/h/~}
# Slices: arithmetic, negative values and the ends.
s=abcdef n=2
p "${s:1:2}" "${s: -2}" "${s:(-2)}" "${s:2:-1}" "${s:6}" "${s:9}" "${s: -9}" "${s:1?2:3:2}" "${s:n+1:n}" "${s:$n}" "${s:0:99}" "${s::2}" "${s:1:}." "${s:"1":"1"}" "${s: -6:1}"
(p "${s:2:-5}"; echo not here) 2>/dev/null || echo bad length
p "${e:0:1}" "${nope:0:1}" "${nope-unset}"
a=(x y z); a[7]=w; declare -A m=([k]=1)
p "${a[@]:1:2}"; p "${a[@]:3}"; p "${a[@]: -1}"; p "${a[@]: -5:1}"; p "${a[@]: -9}"; p "${a[@]:8}"; p "${a[*]:1:2}"; p "${m[@]:0:1}" "${m[@]:1:1}"; p "${m[@]:2}"
p "${a[7]:0:1}" "${a[1]:1}" "${a[@]:0:0}"
(p "${a[@]:0:-1}"; echo not here) 2>/dev/null || echo bad length
set -- 'a 1' b c; p "${@:2}"; p "${@: -1}"; p "${@: -3:1}"; p "${@: -9}"; p "${@:9}"; p "${*:2}"; p ${@:1:1}; p "${@:1:0}"; p "x${@:1:2}y"
(set -- "${@:0}"; echo $#)
# Case, also with a pattern, and each operator on the elements of a list.
s='abc DEF'
p "${s^}" "${s^^}" "${s^^[bc]}" "${s^[bc]}" "${s^^?}" "${s,,}" "${s,}" "${s,,D}" "${e^}" "${nope^^}" ${s^^}
a=(ab cd ''); set -- ab cd
p "${a[@]^}"; p "${a[*]^^}"; p "${a[@]/?/X}"; p "${@/b/y}"; p "${*/b/y}"; p "${@^}"; p "${*^^}"; p "${@#a}"; p "${a[1]//c/-}"; p ${a[@]/c/x y}
# Indirect: a name, a position, an element or a list; the operators apply to the target.
x=y y=1; unset nope; an=(p q); p=P r='an[1]'
p ${!x} ${!x:-d} ${!x/1/2} "${!r}" ${!an} "${!an[0]}" ${!1-none}
r='an[@]'; p "${!r}"; p "${!r/q/Q}"; p "${!r:1}"; r='an[*]'; p "${!r}"; r=@; p "${!r}"; p "${!r:2}"; r='an[n-1]'; p "${!r}"; r='m["k"]'; p "${!r}"
OPTIND=2; p "${!OPTIND}"; n=2; p "${!n}" "${!1-unset}"; r=new; p "${!r:=val}" "$new"; r='?'; p "${!r}"; r='new[0]'; p "${!r}"
an=(); r='an[@]'; set -- "${!r}"; echo $#; r=an; set -- "${!r}" "${!r+x}"; echo $#
for r in 'a b' x:-foo '!x' '#x' 'x}${y' '' ; do (p "${!r}"; echo not here) 2>/dev/null || echo bad name; done
(p ${!nope}; echo not here) 2>/dev/null || echo unset
(set -u; p "${nope-}" "${nope/x/y}"; echo not here) 2>/dev/null || echo unset
# These are `$!` with an operator (XCU 2.5.2).
p "${!-none}" "${!:-none}" "${!+set}"
# A quoted empty pattern matches nothing; with no pattern each byte matches.
s='abc DEF' e=; p "${s^^""}" "${s^""}" "${s,,"$e"}" "${s^^$e}" "${s^^}"
# With flags, the name of an array is its elements, also for a slice (zsh).
a=(abc def ghi); p "${(U)a:1:1}" "${(U)s:1:2}" "${(U)a[@]:1:1}" "${(j:,:)a:1}" "${(U)a: -1}" ${(U)a:1}
a=(abc def); set -- ab cd; p "${()#a}" "${(U)#a}" "${(U)#a[1]}" "${()#s}" "${()a:1:1}" "${()a#a}" "${()@#a}"
