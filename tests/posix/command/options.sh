# XCU command: -- ends the options, - is a command name, and a bad option gives status 2.
command -- false
echo "dashdash=$?"
command -p true
echo "p=$?"
command -z true
echo "bad=$?"
command - true 2>/dev/null
echo "dash=$?"
command
echo "none=$?"
