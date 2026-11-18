# XCU 2.9.1.4: a script with no #! gets the exported variables, not the others.
printf '%s\n' 'echo "[$a] [$b]"' > s
chmod +x s
a=1; export b=2
./s
