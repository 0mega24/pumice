# `unset` of a local of a caller removes that local, and what it hid is seen again (bash, 0038).
# In the function that declared it, it stays a local with no value.
inner() { unset -v x; x=inner; }
mid() { local x=mid; inner; echo "mid $x"; }
x=global; mid; echo "global $x"
outer() { local x=outer; mid; echo "outer $x"; }; x=global; outer; echo "global $x"
own() { local x=own; unset x; echo "own ${x-unset}"; x=own; }; x=global; own; echo "global $x"
over() { local x=over; own2; echo "over $x"; }; own2() { local x=own2; unset x; x=own2; }
x=global; over; echo "global $x"
none() { unset x; }; hidden() { local x=hidden; none; echo "hidden ${x-unset}"; }
unset x; hidden; echo "global ${x-unset}"
# `getopts` also removes `OPTARG`, but the local of a caller stays.
clear() { getopts ab: o -a; echo "clear ${OPTARG-unset}"; OPTARG=clear; }
keep() { local OPTARG=keep OPTIND=1; clear; echo "keep $OPTARG"; }
OPTARG=global; keep; echo "global $OPTARG"
