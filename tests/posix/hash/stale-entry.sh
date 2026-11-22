# XCU 2.9.1.4: a program that was found earlier and is now gone is searched for again.
mkdir a b
PATH=$PWD/a:$PWD/b:$PATH
printf '#!/bin/sh\necho b\n' >b/cmd1
chmod +x b/cmd1
cmd1
printf '#!/bin/sh\necho a\n' >a/cmd1
chmod +x a/cmd1
rm b/cmd1
cmd1
