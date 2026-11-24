# B2 is off in posix mode: an error at run time, or the POSIX meaning.
t() { (eval "$1"; echo "here $?"); echo $?; }
set -o posix
n=5 e='1 + 2'
t 'echo $((n++))'
t 'echo $((--n)) $n'
t 'echo $((1, 2))'
t 'echo $((2 ** 3))'
t 'echo $((16#f))'
t 'echo $((e))'
t 'echo $((n[0]))'
t 'echo $(("1"))'
t '((1))'
t '[[ a == a ]]'
t 'for ((;;)); do break; done'
t 'let 1'
t 'test -v n'
t 'test -o noglob'
p=+5; echo $((n + -1)) $((- -n)) $((p + 1))
