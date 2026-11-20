# XCU cd: -L (the default) keeps the link name in PWD; -P gives the physical folder.
base=$(pwd -P)
cd "$base"
mkdir -p real/inner
ln -s real/inner link
cd link
echo "${PWD#"$base"}"
cd ..
echo "${PWD#"$base"}"
cd -L link
echo "${PWD#"$base"} ${OLDPWD#"$base"}"
cd "$base"
cd -P link
echo "${PWD#"$base"}"
cd ..
echo "${PWD#"$base"}"
cd "$base"
cd real/../link/.
echo "${PWD#"$base"}"
cd "$base//real///inner/"
echo "${PWD#"$base"}"
