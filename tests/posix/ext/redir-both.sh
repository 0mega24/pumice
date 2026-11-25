# `&>` and `&>>` send standard output and standard error to a file (0035). The output is that of bash.
cd "$TMP" || exit 1
f() { echo out; echo err >&2; }
f &>a; echo "status $?"; cat a
f &>>a; cat a
&>b f; cat b
f 2&>c; cat c
echo x >d &>e; echo "d=[$(cat d)] e=[$(cat e)]"
set -C; f &>a; echo "noclobber $?"; set +C
f &>/nonexistent/x; echo "bad $?"
{ f; } &>g; cat g
