# trap: a condition that is not a signal is an error with status 1; the shell continues.
trap 'echo x' NOSUCH
echo "status $?"
trap 'echo y' int
trap
