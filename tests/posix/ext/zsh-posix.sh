# What zsh adds is off in posix mode: `print`, `setopt` and `unsetopt` are not commands, and the
# parameter flags are an error at run time.
t() { (eval "$1") 2>/dev/null; echo $?; }
a=1
set -o posix
t 'print x'
t 'setopt errexit'
t 'unsetopt errexit'
t 'echo ${(U)a}'
t 'echo ${(j:,:)a}'
set -- a b; t 'echo ${(j:,:)@}'
t 'command setopt errexit'
t 'command print enabled'
t 'command -v print'
t 'echo ${()x}'
