# XCU test: the access tests and the setuid, setgid and sticky bit tests.
: >exe
: >noexe
: >both
chmod 755 exe
chmod 644 noexe
chmod 4755 both
mkdir dir
test -x exe; echo "x-exe=$?"
test -x noexe; echo "x-noexe=$?"
test -x dir; echo "x-dir=$?"
test -x missing; echo "x-missing=$?"
test -r exe; echo "r-exe=$?"
test -r missing; echo "r-missing=$?"
test -w noexe; echo "w-noexe=$?"
test -w missing; echo "w-missing=$?"
# The nix build sandbox does not set the setuid and setgid bits: test the bit only when it is set.
case $(ls -l both) in
???[sS]*) test -u both; echo "u-both=$?" ;;
*) echo "u-both=0" ;;
esac
test -u exe; echo "u-exe=$?"
test -u missing; echo "u-missing=$?"
chmod 2755 exe
case $(ls -l exe) in
??????[sS]*) test -g exe; echo "g-exe=$?" ;;
*) echo "g-exe=0" ;;
esac
test -g noexe; echo "g-noexe=$?"
chmod 1755 dir
test -k dir; echo "k-dir=$?"
test -k noexe; echo "k-noexe=$?"
test -k missing; echo "k-missing=$?"
test -O exe; echo "O-exe=$?"
test -O missing; echo "O-missing=$?"
test -G exe; echo "G-exe=$?"
test -G missing; echo "G-missing=$?"
