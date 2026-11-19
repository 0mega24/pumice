# XCU 2.9.4.5: the status of a loop is that of the last body, or 0 when no body ran.
false; while false; do :; done; echo $?
i=0; while [ $i -lt 2 ]; do i=$((i + 1)); false; done; echo $?
false; until true; do :; done; echo $?
i=0; until [ $i -ge 1 ]; do i=$((i + 1)); (exit 4); done; echo $?
