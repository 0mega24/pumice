# `cd` gives the folders, not the files.
. "${0%/*}/../fixtures/setup"
. "${0%/*}/../fixtures/bash-completion"
mkdir -p work/docs work/downloads
: >work/data
cd work
words cd d
words cd docs
