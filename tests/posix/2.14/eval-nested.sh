# XCU 2.14 eval: the arguments are joined with spaces and parsed again, also in an eval.
x=deep
eval 'eval "echo \$x"'
eval echo a   b
eval 'y=1;' 'echo $y'
