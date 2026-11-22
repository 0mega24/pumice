# XCU set -h: utilities that a function names are looked up when the function is defined.
set -h
hash -r
f() {
    ls
    if true; then touch hi; fi
    while false; do rm hi; done
}
hash | wc -l | tr -d ' '
