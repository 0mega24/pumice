# XCU test: the string operators, each true and false.
test -n x; echo "n-true=$?"
test -n ""; echo "n-false=$?"
test -z ""; echo "z-true=$?"
test -z x; echo "z-false=$?"
test abc = abc; echo "eq-true=$?"
test abc = abz; echo "eq-false=$?"
# `==` is `=` in the default mode (0035); dash gives the error.
(set -o posix) 2>&- && set -o posix
test abc == abc; echo "eqeq-true=$?"
test abc == abz; echo "eqeq-false=$?"
(set +o posix) 2>&- && set +o posix
test abc != abz; echo "ne-true=$?"
test abc != abc; echo "ne-false=$?"
test abc \< abz; echo "lt-true=$?"
test abz \< abc; echo "lt-false=$?"
test abc \< abc; echo "lt-same=$?"
test abz \> abc; echo "gt-true=$?"
test abc \> abz; echo "gt-false=$?"
test abc \> abc; echo "gt-same=$?"
test a \< ab; echo "lt-prefix=$?"
test "" = ""; echo "eq-empty=$?"
test -n = -n; echo "operator-as-string=$?"
test "a b" = "a b"; echo "space=$?"
