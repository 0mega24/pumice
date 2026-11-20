# pwd is a built-in: it works with no PATH to find a program.
base=$PWD
old=$PATH
PATH=/nonexistent
out=$(pwd)
s=$?
PATH=$old
echo "${out#"$base"}.$s"
