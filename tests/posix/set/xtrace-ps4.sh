# The value of PS4 is expanded for each trace line.
exec 2>&1
n=0
PS4='[$n] '
set -x
echo one
n=1
echo two
PS4='$(echo sub)> '
echo three
PS4=
echo four
unset PS4
echo five
