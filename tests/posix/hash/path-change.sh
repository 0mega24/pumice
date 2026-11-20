# XCU hash: after hash -r a program is found again in the new PATH.
mkdir one two
printf '#!/bin/sh\necho one\n' >one/tool
printf '#!/bin/sh\necho two\n' >two/tool
chmod +x one/tool two/tool
PATH=$PWD/one
hash tool
tool
PATH=$PWD/two
hash -r
hash tool
tool
