# A condition of `trap` can start with `SIG` (bash).
trap 'echo usr' SIGUSR1
kill -s USR1 $$
trap - SIGUSR1
trap '' SIGUSR1
kill -s USR1 $$
trap 'echo bye' EXIT
trap x SIGNOPE || echo "s$?"
