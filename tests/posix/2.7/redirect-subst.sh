# XCU 2.7: a substitution in a redirection target, for each kind of command.
echo one >$(echo f1)
{ echo two; } >$(echo f2)
(echo three) >$(echo f3)
/bin/echo four >$(echo f4)
cat f1 f2 f3 f4
