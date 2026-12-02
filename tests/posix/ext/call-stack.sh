# FUNCNAME and BASH_SOURCE come from the calls and sourced files that run.
echo "top [${FUNCNAME-u}] [${FUNCNAME[@]}] ${#FUNCNAME[@]} [${BASH_SOURCE[@]##*/}] ${#BASH_SOURCE[@]}"
cat > lib.sh <<'X'
echo "lib [${FUNCNAME[@]}] ${#FUNCNAME[@]} [${BASH_SOURCE[@]##*/}]"
h() { echo "h [${FUNCNAME[@]}] [${BASH_SOURCE[@]##*/}]"; }
g() { inner() { echo "inner [${BASH_SOURCE[@]##*/}]"; }; }
h
return 3
X
f() {
    echo "f [$FUNCNAME] [${FUNCNAME[1]}] ${#FUNCNAME[@]} [${FUNCNAME[@]}] [${FUNCNAME-x}] [${FUNCNAME[*]}]"
    v=FUNCNAME; echo "[${!v}] [${!FUNCNAME[@]}] [${FUNCNAME[@]:1}] ${#FUNCNAME} ${FUNCNAME#f} ${FUNCNAME[-1]} ${FUNCNAME[7]-none}"
    [[ $FUNCNAME == f && -v FUNCNAME && -v FUNCNAME[1] ]] && echo dbracket
    (( ${#FUNCNAME[@]} == 3 )) && echo arith
    test -v 'BASH_SOURCE[2]'; echo $?
    echo "$(echo "sub ${FUNCNAME[0]}")"; (echo "subshell ${FUNCNAME[@]}")
}
k() { f; }
k
. ./lib.sh; echo $?
h
s() { source lib.sh; echo "s [${FUNCNAME[@]}]"; }; PATH=.:$PATH; s >/dev/null; echo $?
g; inner
r() { return 5; }; r; echo "$? [${FUNCNAME[@]}] ${#BASH_SOURCE[@]}"
FUNCNAME=zz; echo "$? [${FUNCNAME-u}]"
a() { FUNCNAME=zz; echo "$? $FUNCNAME"; FUNCNAME[3]=q; echo "${FUNCNAME[@]}"; }; a
BASH_SOURCE=zz; echo "$? ${BASH_SOURCE##*/}"
trap 'echo "trap [${FUNCNAME[@]}] [${BASH_SOURCE[@]##*/}]"' USR1
t() { kill -USR1 $$; :; }; t; kill -USR1 $$
(x() { trap 'echo "exit [${FUNCNAME[@]}]"' EXIT; exit 0; }; x)
(set -u; echo "${BASH_SOURCE##*/}"; q() { echo "$FUNCNAME"; }; q)
(set -u; echo "$FUNCNAME") 2>/dev/null || echo "unbound"
(unset BASH_SOURCE; echo "$? ${BASH_SOURCE##*/}")
(unset FUNCNAME; echo $?; q() { echo "[${FUNCNAME-u}]"; }; q; FUNCNAME=mine; echo $FUNCNAME)
child() { sh -c 'echo "${FUNCNAME-unset}|${BASH_SOURCE-unset}"'; }
(FUNCNAME=hidden; BASH_SOURCE=hidden; export FUNCNAME BASH_SOURCE; child)
(export FUNCNAME=a BASH_SOURCE=b; child; FUNCNAME=c BASH_SOURCE=d child)
(set -a; FUNCNAME=e; BASH_SOURCE=(f g); printf -v BASH_SOURCE h; read FUNCNAME <<<i; child)
(unset FUNCNAME; export FUNCNAME=mine; child)
export -p | grep -c 'FUNCNAME\|BASH_SOURCE'
# `unset FUNCNAME[0]` takes the call off the stack; the caller's call goes at the return.
f() { echo "${FUNCNAME[@]}"; unset "FUNCNAME[0]"; echo "n=${#FUNCNAME[@]} [${FUNCNAME[@]}]"; }; g() { f; echo "g: ${FUNCNAME[@]}"; }; g
# The unset element is a hole: the others keep their index, and BASH_SOURCE keeps its entries.
f() { unset 'FUNCNAME[0]'; printf '<%s>|<%s>|%s\n' "${FUNCNAME[0]-unset}" "${FUNCNAME[1]-unset}" "${#BASH_SOURCE[@]}"; }; g() { f; }; g
