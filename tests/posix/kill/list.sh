# kill -l: all names, or the name of one signal for an exit status.
kill -l
echo "status $?"
kill -l 130; kill -l 9; kill -l 15; kill -l 143; kill -l 1 2
