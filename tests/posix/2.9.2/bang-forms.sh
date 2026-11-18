# XCU 2.9.2: ! negates a subshell status and a pipeline status.
! (exit 3) && echo a
! true | false && echo b
! true || echo c
