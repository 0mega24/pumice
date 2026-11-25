# Data is never run as code: the name of `unset` is refused when it holds a substitution.
cd "$TMP" || exit
x=1 a=(7 8)
t() { (eval "$1") 2>err; echo $?; [ ! -e ran ] || { echo ran; rm ran; }; }
for ref in 'a[$(: >ran)]' 'a[`: >ran`]' 'a[$((1+1))]' 'a[${x:=$(: >ran)}]' 'a["$(: >ran)"]' 'a[$(: \
>ran)]'; do
  t 'unset "$ref"'
done
t 'unset "a[$x]"; echo ${a[@]}'
t "unset 'a[\$x]'; echo \${a[@]}"
declare -A m=([k]=1 [j]=2); t 'unset "m[k]"; echo ${m[@]}'
