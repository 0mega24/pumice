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
# The assignments before a command are a scope between the caller and the function that it calls.
inner() { unset x; echo "inner:$x"; x=changed; }
temps() { local x=local; x=temp inner; echo "temps:$x"; }; x=global; temps; echo "global:$x"
x=global; x=temp inner; echo "global:$x"
x=global; x=one x=two inner; echo "global:$x"
direct() { local x=local; x=temp command unset x; echo "direct:$x"; }; x=global; direct; echo "global:$x"
# That scope is no function: `local`, `declare` and `FUNCNAME` do not see it.
tmp() { t=1 local y=in; t=1 declare z=in; echo "$y $z"; }; tmp; echo "${y-unset} ${z-unset}"
t=1 local y 2>/dev/null || echo "no function"
t=1 command eval 'echo "${FUNCNAME-unset}"'
# The place of `getopts` goes with `OPTIND`.
back() { unset OPTIND; }
opts() { local OPTIND=1; getopts xy o -xy; back; getopts xy o -xy; echo "opts:$o"; }
OPTIND=1; opts; getopts xy o -xy; echo "global:$o"
# After the removal `read`, a subshell and a function that a trap calls see the outer variable.
rd() { unset x; read x <<'E'
from-read
E
}
reads() { local x=local; rd; echo "reads:$x"; }; x=global; reads; echo "global:$x"
sub() { unset x; (echo "sub:$x"; x=sub; echo "sub:$x"); echo "after:$x"; }
subs() { local x=local; sub; echo "subs:$x"; }; x=global; subs; echo "global:$x"
act() { unset x; echo "act:$x"; x=trapped; }
traps() { local x=local; trap act USR1; kill -USR1 $$; trap - USR1; echo "traps:$x"; }
x=global; traps; echo "global:$x"
