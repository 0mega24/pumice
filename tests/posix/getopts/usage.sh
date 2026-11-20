# dash getopts: too few arguments or a bad variable name give status 2.
PATH=/nonexistent
getopts 2>/dev/null
echo "none=$?"
getopts ab 2>/dev/null
echo "one=$?"
getopts ab 1x -a 2>/dev/null
echo "name=$?"
readonly ro
getopts ab ro -a 2>/dev/null
echo "readonly=$?"
getopts ab opt -a
echo "ok=$? $opt $OPTIND"
