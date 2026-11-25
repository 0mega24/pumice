cd /
setopt pushd_silent
pushd /tmp
pushd /dev
echo ~0 ~1 ~2
n=2
cd ~$n
dirs -p
HOME=/dev
pushd /dev
dirs
dirs -l
dirs -c
dirs
