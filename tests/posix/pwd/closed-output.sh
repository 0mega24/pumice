# XCU 1.4: a built-in that can not write its output reports it, and the status is 1.
pwd >&-
echo "pwd=$?"
type cd >&-
echo "type=$?"
export -p >&-
echo "export=$?"
