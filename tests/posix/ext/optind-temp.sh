# `OPTIND=1 cmd` leaves the place of getopts (bash).
set -- -a -b -c
getopts abc o; getopts abc o; echo "o=$o O=$OPTIND"
OPTIND=1 true; echo "O=$OPTIND"; getopts abc o; echo "o=$o O=$OPTIND"
OPTIND=1 env >/dev/null; echo "O=$OPTIND"; getopts abc o; echo "o=$o O=$OPTIND"
g() { :; }
OPTIND=1 g; echo "O=$OPTIND"; getopts abc o; echo "o=$o O=$OPTIND"
OPTIND=1 getopts abc o; echo "in $o"; echo "O=$OPTIND"; getopts abc o; echo "o=$o O=$OPTIND"
getopts abc o; getopts abc o; echo "o=$o O=$OPTIND"
OPTIND=1 getopts abc o; echo "in: o=$o"
echo "O=$OPTIND"
getopts abc o; echo "o=$o O=$OPTIND"
f() { getopts abc o; echo "f o=$o O=$OPTIND"; }
OPTIND=1 f; echo "O=$OPTIND"
getopts abc o; echo "o=$o O=$OPTIND"
# `command getopts` is getopts.
set -- -a -b -c; OPTIND=1; getopts abc o; X=1 command getopts abc o; echo "$o:$OPTIND"; getopts abc o; echo "$o:$OPTIND"
