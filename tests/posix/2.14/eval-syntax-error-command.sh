# XCU 2.8.1: command removes the special properties of eval only for a special built-in utility
# error, not for a shell language syntax error. dash goes on here.
command eval 'if'
echo survived
