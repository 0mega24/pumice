declare s='a "b" $c \d' e
declare -i n=1+2; n+=4; n=n*2
declare -x ex=1
declare -r ro=(1 '2 3')
declare -A m=([k]='v w' [a]=)
declare -p s e n ex ro m; echo $?
declare -p nosuch; echo $?
echo "$(declare -pr | grep ' ro=')" "$(declare -pA)"
sh -c 'echo $ex ${ro-unset}'
export exa=(1); sh -c 'echo ${exa-unset}'
readonly ra=(x); (ra[0]=y; echo no); echo $?
eval "$(declare -p s | sed s/s=/t=/)"; [ "$s" = "$t" ] && echo same
w='a b'; declare c=$w d=~/x; echo "$c" "${d#"$HOME"}"
export x1+=p; x1+=q; declare x1+=r i1[2]=z; echo $x1 "${!i1[@]}"
f() { echo hi; }
declare -f f nosuch; echo $?
declare -F | grep ' f$'; declare -F f
declare -Z; echo $?
declare 1x; echo $?
set | grep -E '^(m|n)='
readonly -p | grep ' ra='
eval "$(declare -p m | sed 's/ m=/ m2=/')"; echo "${m2[k]}" ${#m2[@]}
command export y=$w; echo "$y"
eval "$(declare -f f)"; f
