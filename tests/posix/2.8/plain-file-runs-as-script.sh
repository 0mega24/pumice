# XCU 2.8: a file with no interpreter runs as a script.
printf 'echo one\nexit 5\n' >plain
chmod +x plain
./plain
