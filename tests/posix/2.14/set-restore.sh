# XCU 2.14 set: the output of set +o, run as input, restores the options.
set -aeu
set -o > saved
state=$(set +o)
set +aeu -f
eval "$state"
set -o | cmp - saved && echo same
