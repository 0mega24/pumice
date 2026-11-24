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
declare -Z; echo $?
declare 1x; echo $?
set | grep -E '^(m|n)='
readonly -p | grep ' ra='
eval "$(declare -p m | sed 's/ m=/ m2=/')"; echo "${m2[k]}" ${#m2[@]}
command export y=$w; echo "$y"
eval "$(declare -f f)"; f
# A read-only variable keeps its value, its kind and its attributes.
readonly rk=x; for o in -a -A -i -ax '-g -A'; do declare $o rk; echo $?; done; declare -p rk
readonly ru; declare -A ru; echo $?; declare -p ru
rl=(x); readonly rl; declare -A rl; echo $?; declare -x rl; declare -p rl
# The integer attribute holds for each way to write a variable.
declare -i iv; export iv=1+2; echo "$iv"; unset iv
declare -i iv; echo "${iv:=1+2}" "$iv"
for iv in 2+2 iv+1; do echo "$iv"; done
echo 3+4 >int; read iv <int; echo "$iv"
iv=8; iv+=1+1; echo "$iv"; declare iv=5+6; echo "$iv"
declare -ai ia=(1+1); : "${ia[2]:=2+2}"; ia[0]+=3; echo "${ia[@]}"
declare -i go; getopts abc go -a; echo "$go"
readonly iv=6+6; echo "$iv"
# The operands are declared in source order.
declare -i on=1 on+=2; echo "$on"
declare ox=1 oy=(1) oy+=(2) ox+=2 1x oz+=3; echo "$? $ox ${oy[@]} $oz"
export oe=1 oe+=2 oe+=3; echo "$oe"
declare -r or=(1 2) os=3 ot+=4; declare -p or os ot
ol() { local x=1 x+=2 y=(1) y+=(3); echo "$x ${y[@]}"; }; ol
declare ov=1 -x ow+=2 2>/dev/null; echo "$? $ov $ow"; declare -- ov+=1; echo "$ov"
