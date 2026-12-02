# In posix mode `unset` of a local of a caller keeps the local.
set -o posix
inner() { unset x; x=inner; }
mid() { local x=mid; inner; echo "mid $x"; }
x=global; mid; echo "global $x"
