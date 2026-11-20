# XCU cd: PWD and OLDPWD change; cd - goes back and writes the new folder.
base=$PWD
mkdir a b
cd a
echo "${PWD#"$base"} ${OLDPWD#"$base"}"
cd ../b
echo "${PWD#"$base"} ${OLDPWD#"$base"}"
out=$(cd -)
echo "${out#"$base"}"
cd -- - >/dev/null
echo "${PWD#"$base"}"
cd ..
echo "${PWD#"$base"}.$?"
