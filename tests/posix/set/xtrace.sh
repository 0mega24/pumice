# set -x writes each expanded simple command to standard error after PS4, with no quoting.
exec 2>&1
set -x
echo a "b c" "" 'q' d\"e
x=1 y="a b" echo hi
x=1 y=2
echo a >/dev/null
>/dev/null
echo $((1+2)) $(echo sub)
echo *.nomatch "a*" '$x' a\ b
f() { echo "in $1"; }
f "a b"
for i in 1 2; do echo $i; done
if true; then echo t; fi
case a in a) echo c;; esac
(echo subshell)
true | cat
export A=1 B
a=1; b="x y"
false && echo not-run
echo tab	x
set +x
echo off
