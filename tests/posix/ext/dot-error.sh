printf 'a=(1 2)\n' >bad.sh
( . ./bad.sh )
echo s$?
