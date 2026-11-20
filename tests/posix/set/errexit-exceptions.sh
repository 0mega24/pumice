# set -e does not apply to a condition, to a command of && or || that is not the last, or to !.
(set -e; if false; then :; fi; echo if)
(set -e; while false; do :; done; echo while)
(set -e; until true; do :; done; echo until)
(set -e; false && echo x; echo and)
(set -e; false || echo or)
(set -e; ! true; echo bang)
(set -e; ! false; echo bang2)
(set -e; false | true; echo pipe-last-ok)
# The last command of the list counts, but only when it runs.
(set -e; true && false && true; echo and-chain)
(set -e; true && false; echo not-reached); echo "status $?"
(set -e; false || false; echo not-reached); echo "status $?"
(set -e; if true; then false; echo not-reached; fi); echo "status $?"
(set -e; true | false; echo not-reached); echo "status $?"
(set -e; false & echo async)
