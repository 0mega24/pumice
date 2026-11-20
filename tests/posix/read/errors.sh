# XCU read: no variable, a bad option, a bad name and a read-only variable give status 2.
PATH=/nonexistent
read </dev/null 2>/dev/null
echo "none=$?"
read -z a </dev/null 2>/dev/null
echo "option=$?"
read 1x </dev/null 2>/dev/null
echo "name=$?"
readonly ro=1
read ro <<X 2>/dev/null
v
X
echo "readonly=$? $ro"
read -r -- a <<X
dd
X
echo "dashdash=$? $a"
