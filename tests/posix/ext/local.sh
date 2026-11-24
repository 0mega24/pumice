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
