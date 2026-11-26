# Each line is one error of float arithmetic. The shell that evaluates it ends or the command fails.
for e in 1.5.x '1 . 5' '3 .5' a.b . .e1 1..2 1.2.3 1e 5.e 1e+ 1.5e3x 0x1.8 '2#1.1' '(-8)**(1./3)' '1/0+1.5' '1.5+1/0' '1%0' '++1.5' '1.5=2'; do
    ( eval "echo \$(( $e ))" ) >/dev/null 2>&1 || echo "error: $e"
done
( x=2; (( x /= 0 )); echo "$? $x" ) 2>/dev/null
( x=1.5abc; echo $((x)) ) 2>/dev/null || echo "error: text"
