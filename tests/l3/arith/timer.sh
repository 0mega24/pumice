# The `timer` of a daily .zshrc, unmodified. psh has the clock variables at once; zsh needs the module.
if [ -n "${ZSH_VERSION-}" ]; then zmodload zsh/datetime; fi
timer() { local start=$EPOCHREALTIME; "$@"; printf "Runtime: %.6f seconds\n" $(( EPOCHREALTIME - start )); }
out=$(timer sleep 0.1)
case $out in 'Runtime: 0.1'[0-9]*' seconds') echo timed ;; *) echo "bad: $out" ;; esac
a=$EPOCHSECONDS; echo $((a > 1700000000)) $((EPOCHSECONDS - a < 5)) $((EPOCHREALTIME - a >= 0))
case $EPOCHREALTIME in [0-9]*.[0-9]*) echo real ;; esac
case $EPOCHSECONDS in *[!0-9]*) ;; *) echo whole ;; esac
echo ${#EPOCHSECONDS} ${EPOCHSECONDS+set}
