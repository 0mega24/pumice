# Data is never run as code: a substitution in the text of a variable or an operand is an error.
bad='a[$(echo ran >&2; echo 0)]' bq='a[`echo ran >&2`]' pe='${x}' x=1; a=(7)
t() { (eval "$1"; echo "$?") 2>err; grep -c ran err; rm err; }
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
