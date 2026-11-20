# XCU pwd: -L writes PWD when it names the folder, -P the physical folder; the last option wins.
base=$(pwd -P)
mkdir real
ln -s real link
cd "$base"
cd link
out=$(pwd)
echo "${out#"$base"}"
echo "$(pwd -L)" "$(pwd -P)" | sed "s#$base##g"
echo "$(pwd -P -L)" "$(pwd -L -P)" | sed "s#$base##g"
pwd -x
echo $?
