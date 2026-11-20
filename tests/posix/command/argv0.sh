# command -p: the name stays argv[0]; only the path comes from the default search.
command -p sh -c 'echo "$0"'
command -p -- sh -c 'echo "$0"'
command -p nosuchprogram; echo "not found $?"
