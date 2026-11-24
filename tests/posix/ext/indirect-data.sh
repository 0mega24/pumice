# The text of a variable is data: a subscript in it gives a command no chance to run. bash runs it.
exec 3>&1
t() { (eval "$1") 2>/dev/null; echo "<$?>"; }
a=(zero one two) i=1 k='a b' e=echo; declare -A m=([a b]=both [x]=ex)
for s in '$(echo RAN >&3)0' '`echo RAN >&3`0' '$\
(echo RAN >&3)0' '${z:=$(echo RAN >&3)0}' '$\
{z:=0}' '${a[$(echo RAN >&3)0]}' '$((1+$(echo RAN >&3)0))' '"$(echo RAN >&3)0"' '$\
((a[0]))' '${!i}' '${#i}'; do
    ref="a[$s]"; t 'echo "${!ref}"'; t 'echo "${!ref:=v}" ${!ref/z/y}'; t 'echo $((ref))'
    ref="m[$s]"; t 'echo "${!ref}"'; t '[[ -v $ref ]]'
done
for s in 1 '$i' '${i}' '"$i"' -1 i+1 '$i+1'; do ref="a[$s]"; t 'echo "${!ref}"'; done
for s in '$k' '"a b"' '${k}' x "'a b'"; do ref="m[$s]"; t 'echo "${!ref}"'; done
ref='a[-9]'; t 'echo "${!ref}"'; t 'echo "${!ref:=v}"'; ref='a[1]}$(echo RAN >&3)'; t 'echo "${!ref}"'
for i in 'a[$(echo RAN >&3)0]' '$(echo RAN >&3)0'; do ref='a[$i]'; t 'echo "${!ref}"'; ref='a[i]'; t 'echo "${!ref}"'; done
