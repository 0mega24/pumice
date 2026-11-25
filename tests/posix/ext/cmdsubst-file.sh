# `$(<file)` reads the file, with no fork (0035). Only a lone redirection is this form. The output is that of bash.
cd "$TMP" || exit 1
printf 'one\ntwo\n\n\n' >f
x=$(<f); echo "[$x]"
x=$(< f); echo "[$x]"
n=f; x=$(<$n); echo "[$x]"
x=$(<f cat); echo "[$x]"
x=$(<f >g); echo "[$x]"
x=$(<f; echo y); echo "[$x]"
x=$(! <f); echo "[$x] $?"
x=$(<f &); echo "[$x]"; wait
x=$(0<f); echo "[$x]"
{ x=$(<nosuch); } 2>/dev/null; echo "status $?"
