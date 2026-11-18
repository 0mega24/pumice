# XCU 2.6.2: smallest and largest match, for prefix and suffix.
x=a/b/c
echo ${x#*/} ${x##*/} ${x%/*} ${x%%/*} ${x#a*c} ${x%%a*c}
x=aaa
echo ${x#a} ${x##a*} ${x%a} ${x%%a*} ${x#*a*a}
