# In posix mode `mapfile`, `readarray` and `bind` are not found, and `type` has no `-t`, `-p`, `-P`.
exec 2>/dev/null
set -o posix
mapfile a </dev/null; echo $?
readarray a </dev/null; echo $?
bind -v; echo $?
for o in -t -p -P; do type $o cd; echo $?; done
