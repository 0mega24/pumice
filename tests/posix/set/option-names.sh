# XCU 2.14: every option name and letter of set, and the list that set -o prints.
set -o ignoreeof -o nolog -o vi -o allexport -o notify -o noclobber -o errexit -o noglob
set -o | grep ' on$'
set +o ignoreeof +o nolog +o vi
set +o | grep -c '^set -o '
set +abCefmnuvx
set -abCefuvx
echo "$-"
set +o allexport +o notify
set -o | grep -c ' on$'
