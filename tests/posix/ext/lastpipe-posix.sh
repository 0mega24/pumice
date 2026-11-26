# In posix mode the last command of a pipeline runs in a child, also after `shopt -s lastpipe`.
command set -o posix 2>/dev/null
shopt -s lastpipe 2>/dev/null
x=old; echo a | read x; echo "$x"
