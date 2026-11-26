# `declare -F` (bash): the names of the functions, sorted; with names, each one that exists.
b() { :; }; a() { :; }; _c() { :; }; B() { :; }
declare -F; echo $?
declare -F -- b a; echo $?
declare -F b nosuch a; echo $?
declare -F -- nosuch >/dev/null 2>&1; echo $?
typeset -F a
