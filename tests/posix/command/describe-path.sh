# XCU command -v: an alias is its definition; a utility and a name with a slash are absolute paths.
alias abc='echo ABC'
command -v abc
case $(command -v echo) in /*) echo echo absolute ;; *) echo echo relative ;; esac
>foo
chmod +x foo
case $(command -v ./foo) in /*/foo) echo foo absolute ;; *) echo foo relative ;; esac
command -v cd
