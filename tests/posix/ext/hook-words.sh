# The words of the init texts of tools, in a script; no hook runs there. Posix mode refuses them.
chpwd() { echo hook; }
cd -q / && pwd
cd -Pq / && cd / && pwd
[[ -o history ]] || echo script
setopt localtraps 2>/dev/null || echo "s$?"
# Job control and the locale also have a state outside the options, so they stay.
f() { setopt localoptions; set -m; LC_ALL=C; }
LC_ALL=C.UTF-8 x=é; f; [[ -o monitor ]] && echo "m${#x}"
set -o posix
(cd -q /) 2>/dev/null || echo "s$?"
(trap : SIGINT) 2>/dev/null || echo "s$?"
