# The descriptor of a process substitution is not one that a redirection of the command uses, and it
# is the script's when a redirection that stays replaces it. 100 is the first number that psh tries.
f() { cat "$1"; }
cat <(echo one) 100</dev/null; f <(echo two) 100</dev/null
cat <(echo three) <(echo four) 100</dev/null 101</dev/null 102</dev/null
while read -r x; do echo "$x"; done 100</dev/null < <(echo five)
{ cat <(echo six); } 100</dev/null; cat 100</dev/null <(echo seven) 99</dev/null 101</dev/null
exec 100< <(echo eight); cat <&100; exec 100<&-
g() { exec 100< <(echo nine); :; }; g; cat <&100; exec 100<&-
exec 100</dev/null 101< <(echo ten); cat <(echo eleven) <&101; exec 100<&- 101<&-
h() { exec 100</dev/null; }; h <(echo twelve); true <&100 && echo open; exec 100<&-
