# The clock variables are computed when read; an assignment has no effect (0039).
EPOCHSECONDS=1; echo $?; [ "$EPOCHSECONDS" -gt 1700000000 ] && echo kept
EPOCHREALTIME=1; echo $?; case $EPOCHREALTIME in 1) echo changed ;; *.??????) echo six ;; esac
[[ -v EPOCHSECONDS ]] && echo set; set -u; : $((EPOCHSECONDS)) && echo "nounset ok"
