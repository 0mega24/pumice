# dash: the status of a function call is not cut to 8 bits. POSIX leaves the case unspecified.
f() { return 300; }
f
echo $?
