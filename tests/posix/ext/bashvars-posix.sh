# Posix mode has no call stack variables, no `-v`, no `%q` and no `;;&`, and the options of `shopt`
# have no effect (0034, 0037).
shopt -s failglob nocasematch
set -o posix
f() { echo "${FUNCNAME-u} ${BASH_SOURCE-u}"; }; f
FUNCNAME=plain; echo "$FUNCNAME"
printf -v x a; echo "$? ${x-u}"
printf %q a; echo " $?"
(eval 'case a in a) ;;& esac'; echo no); echo $?
echo zz*; echo "$?"
case ABC in abc) echo folded;; *) echo not;; esac
