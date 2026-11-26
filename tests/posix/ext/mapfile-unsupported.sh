# The callback and origin options of `mapfile` are errors in psh; the array stays.
a=(k)
for o in -C -c -O; do mapfile $o 1 a </dev/null; echo "$? ${a[@]}"; done
