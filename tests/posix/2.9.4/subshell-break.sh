# XCU 2.14 break: a break in a subshell does not leave a loop of the shell around it.
for x in a b; do
    (
        for y in c d; do
            break 2
        done
        echo $x
    )
done
