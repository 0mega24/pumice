# The glob options of shopt: listing, status, and effect on a pattern.
g() { grep -E '(^| )(dotglob|globstar|nocaseglob|nullglob)( |	|$)'; }
mkdir d; touch d/.hid d/Vis d/vis2
shopt | g
shopt -p | g
shopt nullglob; echo "status $?"
shopt -s nullglob dotglob nocaseglob globstar
shopt -q nullglob dotglob; echo "q $?"
shopt -p nullglob
shopt -s | g
shopt -u nullglob; shopt -q nullglob nocaseglob; echo "q $?"
echo d/* d/v*
shopt -u dotglob nocaseglob
echo d/* d/v*
shopt -s nullglob
echo d/zz* end
shopt bogus; echo "status $?"
echo **
shopt -su nullglob; echo "status $?"
shopt nullglob
