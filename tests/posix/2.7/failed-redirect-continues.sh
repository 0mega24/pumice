# XCU 2.7: a failed redirection fails the command only.
cat <nope 2>/dev/null; echo after
{ echo no; } >/nonexistent/x 2>/dev/null; echo after
<nope 2>/dev/null; echo after
echo no >/nonexistent/x 2>/dev/null; echo after
