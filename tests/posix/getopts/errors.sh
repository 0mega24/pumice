# dash getopts: a bad option gives ? and no status 1; a missing argument too.
PATH=/nonexistent
parse() {
    OPTIND=1
    while getopts "$@"; do
        echo "opt=$opt arg=${OPTARG:-none} ind=$OPTIND"
    done 2>/dev/null
    echo "end opt=$opt ind=$OPTIND"
}
unset OPTARG
parse ab:  opt -x -a
parse ab:  opt -b
parse :ab: opt -x -a
parse :ab: opt -b
parse :ab: opt -bq
