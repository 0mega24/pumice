# `complete`, `compgen` and `compopt` are off in posix mode: not found.
exec 2>/dev/null
complete -W 'a b' x
set -o posix
complete; echo $?
compgen -W 'a b'; echo $?
compopt -o nospace; echo $?
set +o posix
complete -p x
