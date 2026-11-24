# Turns one Oils spec file (test/sh_spec.py format) into own-suite cases for bash:
#   awk -v out=DIR -f split.awk FILE.test.sh   writes DIR/001.sh, .out, .status (and .stderr).
# The expected result is the "OK bash" block of a case when it has one, else the default block. A
# case with "N-I bash" or "BUG bash" is not written, and neither is one with no stdout block (its
# output is not checked). A case keeps its index in the file, so its name stays stable. Run it with
# LC_ALL=C: "\u" escapes of JSON values become bytes.

function hex(s,   n, i) {
    n = 0
    for (i = 1; i <= length(s); i++) n = n * 16 + index("0123456789abcdef", tolower(substr(s, i, 1))) - 1
    return n
}

function utf8(cp) {
    if (cp < 128) return sprintf("%c", cp)
    if (cp < 2048) return sprintf("%c%c", 192 + int(cp / 64), 128 + cp % 64)
    return sprintf("%c%c%c", 224 + int(cp / 4096), 128 + int(cp / 64) % 64, 128 + cp % 64)
}

# Decodes a JSON string with its quotes.
function unjson(s,   r, i, c) {
    s = substr(s, 2, length(s) - 2)
    for (i = 1; i <= length(s); i++) {
        c = substr(s, i, 1)
        if (c == "\\") {
            c = substr(s, ++i, 1)
            if (c == "u") { r = r utf8(hex(substr(s, i + 1, 4))); i += 4; continue }
            c = (c == "n") ? "\n" : (c == "t") ? "\t" : (c == "r") ? "\r" : (c == "b") ? "\b" : (c == "f") ? "\f" : c
        }
        r = r c
    }
    return r
}

# Stores one metadata value: v["b" or "d", key]. Gives 0 when the line is not metadata.
function meta(line,   rest, pre, w, who, key, val) {
    rest = substr(line, 4)
    who = "d"
    if (match(rest, /^(OK|BUG)(-[0-9])? +[A-Za-z0-9_+\/]+ +/) || match(rest, /^N-I +[A-Za-z0-9_+\/]+ +/)) {
        pre = substr(rest, 1, RLENGTH)
        rest = substr(rest, RLENGTH + 1)
        split(pre, w, / +/)
        if (("/" w[2] "/") !~ /\/bash\//) who = "x"
        else { who = "b"; if (w[1] == "N-I" || w[1] ~ /^BUG/) skip = 1 }
    }
    if (!match(rest, /^[A-Za-z0-9_-]+:/)) return 0
    key = substr(rest, 1, RLENGTH - 1)
    val = substr(rest, RLENGTH + 1)
    sub(/^[ \t]+/, "", val)
    if (key == "STDOUT" || key == "STDERR") { block = tolower(key); blockwho = who; text = ""; return 1 }
    if (key == "stdout" || key == "stderr") val = val "\n"
    else if (key ~ /-json$/) { sub(/-json$/, "", key); val = unjson(val) }
    if (key == "code") code = val
    else if (who != "x") { v[who, key] = val; has[who, key] = 1 }
    return 1
}

function endblock() {
    if (blockwho != "x") { v[blockwho, block] = text; has[blockwho, block] = 1 }
    block = ""
}

function pick(key) { return has["b", key] ? v["b", key] : has["d", key] ? v["d", key] : "" }

function finish(   base, status) {
    if (!idx) return
    if (!skip && (has["b", "stdout"] || has["d", "stdout"])) {
        base = sprintf("%s/%03d", out, idx)
        printf "%s", code > (base ".sh")
        printf "%s", pick("stdout") > (base ".out")
        status = has["b", "status"] ? v["b", "status"] : has["d", "status"] ? v["d", "status"] : 0
        print status + 0 > (base ".status")
        if (pick("stderr") != "") printf "" > (base ".stderr")
        close(base ".sh"); close(base ".out"); close(base ".status"); close(base ".stderr")
    }
    delete v; delete has
    code = ""; skip = 0; incode = 0; block = ""
}

/^####/ { if (block != "") endblock(); finish(); idx++; next }
!idx { next }
block != "" {
    if (/^##/) endblock()
    else if ($0 !~ /^[ \t]*#/) { text = text $0 "\n"; next }
    else next
}
/^##/ { if (!meta($0)) next; next }
/^[ \t]*#/ { next }
/^[ \t]*$/ { if (incode) code = code "\n"; next }
{ incode = 1; code = code $0 "\n" }
END { if (block != "") endblock(); finish() }
