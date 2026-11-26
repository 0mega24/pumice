# The names of `shopt`: fixed ones, `failglob` and `nocasematch`.
names='dotglob extglob failglob globstar lastpipe localvar_unset no_empty_cmd_completion nocaseglob nocasematch nullglob progcomp'
shopt -p failglob nocasematch progcomp lastpipe localvar_unset; echo $?
shopt progcomp; echo $?
shopt -q lastpipe; echo $?
shopt -s progcomp; echo $?
shopt -u lastpipe localvar_unset; echo $?
compgen -A shopt | grep -xE 'dotglob|failglob|hostcomplete|lastpipe|localvar_unset|nocasematch|progcomp'
shopt -s nocasematch
[[ ABC == a?c ]]; echo $?
[[ ABC != abc ]]; echo $?
[[ ABC =~ ^a(B)c$ ]]; echo "$? ${BASH_REMATCH[@]}"
[[ A == [a-z] && AB == @(ab) && x == "X" ]]; echo $?
case ABC in abc) echo folded;; *) echo not;; esac
# The letters and ranges of a set fold, its classes do not.
for p in '[[:upper:]]' '[[:lower:]]' '[![:upper:]]' '[a[:digit:]]' '[![:digit:]a]' '[A-Z]'; do
    for c in a A; do [[ $c == $p ]]; r=$?; case $c in $p) echo "$p $c $r in";; *) echo "$p $c $r out";; esac; done
done
v=ABC; echo ${v#a}
touch Up; echo u*
[ ABC = abc ]; echo $?
[[ a < B ]]; echo $?
shopt -u nocasematch
[[ ABC == abc ]]; echo $?
[[ ABC =~ abc ]]; echo $?
shopt -s failglob
echo zz*; echo same line
echo "next $?"
x=zz*; echo "$x" [ ${y-'zz*'} "zz*"
for i in zz*; do echo $i; done; echo same line
echo "for $?"
a=(zz*); echo same line
echo hi >out zz*; echo same line
test -e out || echo "not run"
if echo zz*; then echo then; else echo else; fi
{ echo zz*; echo same; }
f() { local l=1; echo zz*; echo same; }; f; echo same line
echo "[${FUNCNAME-u}] [${l-u}]"
(echo zz*; echo same); echo "sub $?"
v=$(echo zz*; echo same); echo "cmdsubst $? [$v]"
eval 'echo zz*; echo same
echo "second line $?"'; echo "eval $?"
printf 'echo zz*; echo same\necho "second line $?"\n' >s.sh; . ./s.sh; echo "source $?"
echo zz* | cat; echo "pipe $?"
w=1 echo zz*
echo "[${w-u}]"
case zz in zz*) echo "case is no glob";; esac
trap 'echo zz*; echo same' USR1; kill -USR1 $$; echo "after trap $?"
(shopt -s nullglob; echo zz*; echo same)
echo "nullglob $?"
(set -e; echo zz* || echo caught; echo same); echo "errexit $?"
echo zz*
shopt -p cdable_vars; shopt -q cdable_vars; echo $?
