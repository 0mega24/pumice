# Sourced by the case runners. A case runs under "env PSH_POSIX_CASE=<id>"; reap kills every process
# that still holds that mark, such as a stopped job in a group of its own. The id holds the work
# folder of the run, so runs at the same time do not kill each other. A session id does not work:
# ptwrap and job control make new sessions and groups, and orphans lose their parent.
# $1 = <id>
reap() {
    grep -alFxz "PSH_POSIX_CASE=$1" /proc/[0-9]*/environ 2>/dev/null | sed 's|/proc/\([0-9]*\)/environ|\1|' | xargs -r kill -KILL 2>/dev/null
    return 0
}
