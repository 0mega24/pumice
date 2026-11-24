# Arrays are off in posix mode: each form is an error at run time (status 2).
t() { (eval "$1"; echo not here); echo $?; }
a=(1 2)
set -o posix
t 'b=(1)'
t 'b[0]=1'
t 'b=1 c[1]=2 true'
t 'declare b=(1)'
t 'export b[1]=x'
t 'echo ${a[0]}'
t 'echo "${a[@]}"'
t 'echo ${!a[@]}'
t 'echo ${#a[@]}'
t 'b+=1'
echo "$a"
set +o posix
echo "${a[1]}"
