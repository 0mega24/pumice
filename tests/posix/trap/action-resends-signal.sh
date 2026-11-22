# A signal that arrives while an action runs waits; its action runs after the current one ends.
n=0
trap 'n=$((n + 1)); [ "$n" -lt 10000 ] && kill -s USR1 $$' USR1
kill -s USR1 $$
echo "$n"
