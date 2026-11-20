# cd is a built-in: it works with no PATH to find a program.
mkdir d
old=$PATH
PATH=/nonexistent
cd d
s=$?
cd ..
t=$?
PATH=$old
echo $s $t
