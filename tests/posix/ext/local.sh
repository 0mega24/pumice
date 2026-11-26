x=global a=(1 2)
g() { echo "g:$x"; x=changed; }
f() {
    local x=f y a=("${a[@]}" 3)
    g; echo "f:$x ${a[*]} ${y-unset}"
    local x; echo "again:$x"
    unset x; echo "${x-unset}"; x=new
}
f; echo "$x ${a[*]} ${y-unset}"
# The frame of each call, also when it ends with return, and in a subshell.
r() { local n=$1; [ $n -eq 0 ] && return 5; r $((n - 1)); echo "$n:$?"; return 5; }
r 2; echo $? ${n-unset}
(local z=1); echo $?
local z; echo $?
t() { local x=$x; echo "t:$x"; }
x=tmp t; echo "$x"
d() { declare dv=1; typeset tv=2; declare -g gv=3; local -i n=2+3; local -r ro=1; echo $dv$tv$gv$n$ro; }
d; echo ${dv-} ${tv-} $gv ${n-} ${ro-}
ro=free; echo $ro
# `-g` reaches the global variable past the locals of each call.
gx=g; g1() { local gx=l; declare -g gx=G; declare -gi gn=1+2; echo "$gx"; }; g1; echo "$gx $gn"
g2() { local gx=h; declare -g gx+=2; g1; declare -g gx+=3; echo "$gx"; }; g2; echo "$gx"
g3() { local ga=l; declare -ga ga=(1 2); declare -g ga+=(3); echo "$ga"; }; g3; echo "${ga[@]}"
g4() { local gu=l; declare -g gu; echo "$gu"; }; g4; echo "${gu-unset}"
g5() { local gr=l; declare -gr gr=1; gr=ok; echo "$gr"; }; g5; declare -p gr
# `exit` in a function keeps its locals for the EXIT trap; a return does not.
(e1() { local ex=l; exit; }; trap 'echo "${ex-unset}"' EXIT; e1)
(e1() { local ex=l; return; }; trap 'echo "${ex-unset}"' EXIT; e1)
(e1() { local ex=l; e2; }; e2() { local ey=m; set -e; false; }; trap 'echo "${ex-unset} ${ey-unset}"' EXIT; e1)
# A local OPTIND has its own place in the arguments.
o1() { local OPTIND=1; getopts abc o -a -b; getopts abc o -a -b; echo "$o"; }
OPTIND=1; o1; getopts abc o -a -b -c; echo "$o"
OPTIND=1; getopts abc o -abc; o1; getopts abc o -abc; echo "$o"
o2() { local OPTIND; getopts abc o -c; echo "$o"; }; o2; getopts abc o -abc; echo "$o"
# After an assignment before it, `local` makes the local of the function, which keeps the value of
# the assignment (0038).
x=g; f() { x=t local x=in; echo $x; }; f; echo $x
f() { x=t local x; echo "${x-unset}"; "$SH" -c 'echo "env ${x-unset}"'; }; f; echo $x
f() { local x=a; x=t local x=in; echo $x; }; f; echo $x
f() { x=t command local x=in; echo $x; }; f; echo $x
f() { x=t declare x=in; echo $x; }; f; echo $x
f() { x+=t local x+=in; echo $x; }; f; echo $x
f() { x=t local y=1; echo $x; }; f; echo $x
f() { x=t local x=in; unset x; echo "${x-unset}"; }; f; echo $x
f() { x=a command command local x=in; x=b local x; echo $x; }; f; echo $x
unset x; f() { x=t local x=in; echo $x; }; f; echo "${x-unset}"
# Also for `OPTIND`: the place of `getopts` comes back with the value.
OPTIND=1; getopts abc o -a -b
h() { OPTIND=1 local OPTIND; getopts abc o -c -c; getopts abc o -c -c; }; h
echo "$OPTIND"; getopts abc o -a -b; echo "$o $OPTIND"
# The place inside a word comes back too.
OPTIND=1; getopts abc o -abc; i() { OPTIND=1 local OPTIND; getopts abc o -c; }; i; getopts abc o -abc; echo "$o"
