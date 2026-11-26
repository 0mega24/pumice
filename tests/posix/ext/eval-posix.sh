# The built-ins and options that bash-completion needs are off in posix mode.
exec 2>/dev/null
set -o posix
eval -- 'echo one'; echo $?
