# Posix mode has integer arithmetic only, and no clock variables (0039). `printf` keeps `%f`.
set -o posix
x=1.5
for e in 1.5 .5 1. 1e3 'x+1'; do
    ( eval "echo \$(( $e ))" ) 2>/dev/null || echo "error: $e"
done
echo ${EPOCHSECONDS-unset} ${EPOCHREALTIME-unset}
EPOCHSECONDS=7; echo $EPOCHSECONDS $((EPOCHSECONDS + 1))
printf '%.2f %g\n' 2.5 1e6
echo $((1.5))
echo not reached
