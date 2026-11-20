# XCU cd: CDPATH folders are searched; a match that is not ./ is written.
base=$PWD
mkdir -p lib/sub here/sub
CDPATH=$base/lib
out=$(cd sub)
echo "${out#"$base"}"
out=$(cd ./sub)
echo "[${out#"$base"}]"
CDPATH=:$base/lib
out=$(cd sub)
echo "[${out#"$base"}]"
CDPATH=$base/nonexistent
cd here
echo "${PWD#"$base"}"
cd "$base/lib"
CDPATH=$base/lib
cd "$base"
out=$(cd .)
echo "[${out#"$base"}]"
out=$(cd ..)
echo "[${out#"$base"}]"
cd "$base/lib"
CDPATH=
cd sub
echo "${PWD#"$base"}"
