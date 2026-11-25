# Extended patterns where the L2 cases do not look: the option off, quoted groups, the `!(` rules.
touch a b 'x(y)'
case a in @(a|b)) echo on;; *) echo off;; esac
echo @(a|b) *(a|b) x*(y|z) !(a) +(a)
g='@(a|b)' v=aab
[[ a == $g ]] && echo test
echo "${v#+(a)}" "${v##@(a)}"
f() { shopt -s extglob; echo @(a|b) "${v##+(a)}"; case b in $g) echo case;; esac; }; f
[[ a == "@(a|b)" ]] || echo quoted
[[ a == @(a"|"b) ]] || echo quoted bar
[[ 'a|b' == @(a"|"b) && 'a)' == @(a")"|\(c) ]] && echo bar
[[ a == @$(echo '(a|b)') ]] && echo substitution
[[ '' == !() ]] || echo not empty
[[ x == !() && x != x!(*) && ab != a!(b) && '' == +(a|) ]] && echo not
!(false) && echo negated
[[ !(a == b) && a != !(a) ]] && echo both
echo "${v//+(a)/X}" "${v%%+(b)}" "${v^^@(a)}" "${v/%+(a|b)/}."
p='x*(y)'; echo $p 'x('@(y)')' @(a,{b,z}) x@((y))
compgen -X '@(two|bin)' -W 'one two three bin'; compgen -X '!@(two|bin)' -W 'one two'; touch c.py c.sh; compgen -f -X '!*.@(py)' -- c
shopt extglob; shopt -u extglob; mkdir d; echo *(/) @(a)
