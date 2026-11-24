setopt pushd_silent
cd /
pushd /tmp
pushd /dev
dirs -p
pushd +1
dirs -p
pushd -0
dirs -p
pushd
dirs -p
popd 2>/dev/null
dirs -p
popd +1
dirs -p
popd 2>/dev/null
echo $?
pushd /nonexistent 2>/dev/null
echo $?
dirs -c
dirs
