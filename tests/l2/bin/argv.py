#!/bin/sh
# The Oils spec/bin/argv.py without Python: prints the arguments as a Python 2 list.
LC_ALL=C exec awk '
function repr(s,   q, r, i, c) {
    q = (index(s, "\047") && !index(s, "\"")) ? "\"" : "\047"
    for (i = 1; i <= length(s); i++) {
        c = substr(s, i, 1)
        if (c == "\\" || c == q) r = r "\\" c
        else if (c == "\n") r = r "\\n"
        else if (c == "\t") r = r "\\t"
        else if (c == "\r") r = r "\\r"
        else if (c < " " || c > "~") r = r sprintf("\\x%02x", code[c])
        else r = r c
    }
    return q r q
}
BEGIN {
    for (i = 1; i < 256; i++) code[sprintf("%c", i)] = i
    for (i = 1; i < ARGC; i++) out = out (i > 1 ? ", " : "") repr(ARGV[i])
    print "[" out "]"
}' "$@"
