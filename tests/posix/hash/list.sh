# XCU hash: with no operand the paths of the remembered utilities are listed (dash), and hash -r clears them.
mkdir bin
printf '#!/bin/sh\n' >bin/tool
chmod +x bin/tool
PATH=$PWD/bin:$PATH
tool
hash | sed "s|$PWD/||"
hash -r
hash | wc -l | tr -d ' '
