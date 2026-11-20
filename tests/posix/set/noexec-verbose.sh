# set -n with -v: the commands are read and shown, not run.
exec 2>&1
set -vn
echo not-reached
echo not-reached-2
