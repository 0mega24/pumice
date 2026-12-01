# A width or precision that no `int` holds is an error with status 1, not an abort.
printf '%3000000000d' 1 2>/dev/null; echo "w=$?"
printf '%.3000000000s' x 2>/dev/null; echo "p=$?"
printf '%3d|\n' 1; echo "ok=$?"
