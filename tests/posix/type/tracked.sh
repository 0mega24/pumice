# XCU type: a program that was found before is a tracked alias, as in dash.
mkdir bin
printf '#!/bin/sh\n' >bin/tool
chmod +x bin/tool
old=$PATH
PATH=bin
type tool
type tool
hash -r
type tool
PATH=$old
