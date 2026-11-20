# set -e in subshells, groups, substitutions, eval and compound commands.
(set -e; (false; echo not-reached); echo not-reached); echo "status $?"
(set -e; (false; echo in-sub) || echo failed; echo after)
(set -e; { false; echo not-reached; }; echo not-reached); echo "status $?"
(set -e; { false; echo in-group; } && echo then; echo after)
(set -e; x=$(false); echo not-reached); echo "status $?"
(set -e; x=$(false; echo a); echo not-reached "$x"); echo "status $?"
(set -e; echo $(false; echo inner))
(set -e; eval false; echo not-reached); echo "status $?"
(set -e; eval 'false; echo in-eval' || :; echo after-eval)
(set -e; for i in 1 2; do false; echo not-reached; done); echo "status $?"
(set -e; case a in a) false; echo not-reached;; esac); echo "status $?"
(set -e; while true; do false; echo not-reached; done); echo "status $?"
(set -e; ! { false; echo in-bang; }; echo after-bang)
(set -e; { ! true; }; echo after-group)
(set -e; (! true); echo not-reached); echo "status $?"
(set -e; (exit 3); echo not-reached); echo "status $?"
(set -e; x=1 false; echo not-reached); echo "status $?"
(set -e; command false; echo not-reached); echo "status $?"
(set -e; /nonexistent-psh-command 2>/dev/null; echo not-reached); echo "status $?"
(set -e; set +e; false; echo after-plus-e)
