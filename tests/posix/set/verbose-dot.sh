# The lines of a sourced file are echoed; those of eval are not.
exec 2>&1
printf 'echo one\necho two\n' >sourced
set -v
. ./sourced
echo end
