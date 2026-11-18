# XCU 2.6.2: a quoted pattern character is plain; one from an unquoted expansion is not.
x="a*b"
echo ${x#"a*"} ${x#a\*} "${x#a*}"
x=abc
p="*"
echo ${x#"*"} ${x#$p} ${x#"$p"} ${x%"?"} ${x%?}
