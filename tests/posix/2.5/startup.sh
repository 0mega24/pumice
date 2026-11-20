# XCU 2.5.3: the shell sets IFS, OPTIND, PPID and PWD at startup.
x=$(printf ' \t\n.')
[ "$IFS" = "${x%.}" ] && echo IFS
echo "OPTIND=$OPTIND"
case $PPID in '' | *[!0-9]*) echo "bad PPID" ;; *) echo PPID ;; esac
case $PWD in /*) echo PWD ;; esac
