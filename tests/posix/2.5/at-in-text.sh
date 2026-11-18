# XCU 2.5.2: "$@" inside other text joins the first and the last parameter to it.
set -- 1 2 3
printf '[%s]' "a$@b"; echo
