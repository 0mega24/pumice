printf 'echo a=(1 2)\n' >bad.sh
( . ./bad.sh ) 2>&1
echo s$?
