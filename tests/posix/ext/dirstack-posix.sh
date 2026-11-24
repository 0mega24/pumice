# The directory stack and named directories are off in posix mode.
exec 2>/dev/null
set -o posix
cd /
pushd /tmp; echo $?
popd; echo $?
dirs; echo $?
hash -d x=/tmp; echo $?
cd +1; echo $?
cd -1; echo $?
echo ~1
