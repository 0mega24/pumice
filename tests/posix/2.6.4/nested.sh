# XCU 2.6.4: the text is expanded before evaluation.
x=
echo $(( $(echo 2) * ${x:-3} ))
