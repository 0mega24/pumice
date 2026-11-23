# XCU 2.8.1: an expansion error ends a non-interactive shell; command removes only the
# special-builtin properties of eval, so it does not stop the exit. dash goes on here.
unset x
command eval ': ${x?missing}'
echo survived
