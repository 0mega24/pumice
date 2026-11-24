# Data is never run as code: a substitution in the text of a variable or an operand is an error.
bad='a[$(: >ran; echo 0)]' bq='a[`: >ran`]' pe='${x}' x=1; a=(7)
cd "$TMP" || exit
t() { (eval "$1"; echo "$?") 2>err; [ -s err ] || echo no message; [ ! -e ran ] || { echo ran; rm ran; }; echo; }
t 'echo $((bad))'
t 'echo $((bq + 1))'
t 'echo $((pe))'
t '((bad))'
t 'let bad'
t 'let "$bad"'
t '[[ bad -eq 7 ]]'
t '[[ $bad -eq 7 ]]'
t '[[ -v $bad ]]'
t 'test -v "$bad"'
t 'test -v "$bq"'
t 'test -v "a[${pe}]"'
t 'for ((bad; 0; )); do :; done'
t 'echo ${a[bad]}'
t 'a[bad]=1'
t 'declare -i n; n=$bad'
