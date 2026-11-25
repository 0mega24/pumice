setopt pushd_silent
cd /
pushd /tmp
(pushd /dev; popd; popd; dirs -p)
dirs -p
