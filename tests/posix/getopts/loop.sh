# XCU getopts: options, grouped letters, option arguments and shift $((OPTIND - 1)).
PATH=/nonexistent
parse() {
    OPTIND=1
    while getopts ab:c opt "$@"; do
        echo "opt=$opt arg=${OPTARG:-none} ind=$OPTIND"
    done
    echo "end=$? opt=$opt ind=$OPTIND"
}
parse -a -b val -c rest
parse -abc
parse -bval -a
parse -ab val -c -- -a
parse x -a
parse
set -- -a -b v one two
while getopts ab: o; do :; done
shift $((OPTIND - 1))
echo "left=$*"
