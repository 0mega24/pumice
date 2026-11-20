# set -e in a function: it applies, unless the call is in a tested place.
f() { false; echo in-f; }
(set -e; f; echo not-reached); echo "status $?"
(set -e; if f; then echo then; fi; echo after-if)
(set -e; f || echo failed; echo after-or)
(set -e; f && echo ok; echo after-and)
g() { return 3; }
(set -e; g; echo not-reached); echo "status $?"
h() { set +e; false; echo in-h; }
(set -e; h; echo after-h)
