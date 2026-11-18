# XCU 2.6.2: bracket expressions; an unmatched [ is a plain byte.
x=abc
echo ${x#[a-b]} ${x#[!a]} ${x#[^a]} ${x%[b-c]} ${x#[b-a]} ${x#[]a]} ${x#[a}
y="[a"
echo ${y#[a} ${y#[} ${y%[a]}
