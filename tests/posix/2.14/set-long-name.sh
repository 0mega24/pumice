# XCU 2.14: set -o name and set +o name use the option names.
set -o nounset -o noglob
echo "$-"
set +o nounset
echo "$-"
