# A width or precision that no `int` holds is an error with status 1, not an abort.
printf '%3000000000d' 1 2>/dev/null; echo "w=$?"
printf '%.3000000000s' x 2>/dev/null; echo "p=$?"
printf '%3d|\n' 1; echo "ok=$?"
# Memory that runs short in any buffer that the width sizes is an error, not an abort.
for f in %80000000s %80000000d %.80000000d %80000000f; do
    ( ulimit -v 131072; printf "$f" 1 >/dev/null 2>&1; echo survived ) 2>/dev/null
done
