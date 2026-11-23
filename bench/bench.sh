#!/bin/sh
# The measures of 0017. Run from the repo root in the dev shell, after `cargo build --release`.
#   bench/bench.sh run    hyperfine runs psh next to dash, bash and zsh and writes target/bench/*.json
#                         and summary.json, and the redraw test runs in release; prints a table.
#   bench/bench.sh check  fails when prompt_ms or redraw_ms of summary.json is more than 20% (and
#                         0.2 ms, the noise of a run) over bench/baseline.json, or over its budget
#                         (100 ms, 16 ms).
# The baseline holds the numbers of one machine (dev-02): to record it, copy target/bench/summary.json
# to bench/baseline.json there.
set -eu
out=target/bench
psh=$PWD/target/release/psh

run() {
    rm -rf "$out"
    mkdir -p "$out"
    work=$(mktemp -d "$out/work.XXXXXX")
    trap 'rm -rf "$work"' EXIT
    # 10,000 lines of plain POSIX: arithmetic, a test, a case, an assignment and a redirected echo.
    awk 'BEGIN { for (i = 0; i < 2500; i++) print "n=$((n + 1))\nif [ \"$n\" -gt 0 ]; then x=\"line $n\"; fi\ncase $x in line*) : ;; esac\necho \"$x\" >/dev/null" }' > "$work/lines.sh"
    hf() {
        name=$1
        shift
        hyperfine -N --warmup 5 --runs 30 --export-json "$out/$name.json" "$@" > /dev/null
    }
    hf start -n dash 'dash -c true' -n bash 'bash -c true' -n zsh 'zsh -c true' -n psh "$psh -c true"
    hf lines -n dash "dash $work/lines.sh" -n bash "bash $work/lines.sh" -n psh "$psh $work/lines.sh"
    # The tests of 0017 print their time, like `98.5µs` or `12.3ms`; this turns it into ms.
    ms() {
        awk -v label="$1" 'index($0, label) { v = $NF; gsub(/[^0-9.a-zµ]/, "", v); u = v; sub(/^[0-9.]+/, "", u)
            sub(/[a-zµ]+$/, "", v); print v * (u == "ns" ? 1e-6 : u == "ms" ? 1 : u == "s" ? 1000 : 1e-3) }'
    }
    cargo test --release -p psh-editor --locked -- --nocapture a_key_press 2>&1 | ms "redraw of a key press" > "$work/redraw"
    cargo test --release -p psh --test interactive --locked -- --ignored --nocapture start_to_the_first_prompt 2>&1 \
        | ms "start to the first prompt" > "$work/prompt"
    mean() { jq -r '.results[] | select(.name == "psh") | .summary.time_wall_clock.mean * 1000' "$out/$1.json"; }
    jq -n --argjson start "$(mean start)" --argjson lines "$(mean lines)" \
        --argjson prompt "$(cat "$work/prompt")" --argjson redraw "$(cat "$work/redraw")" \
        '{c_true_ms: $start, script_ms: $lines, prompt_ms: $prompt, redraw_ms: $redraw}' > "$out/summary.json"
    printf '| measure | shell | mean ms | sd ms |\n|---|---|---:|---:|\n'
    for g in start lines; do
        jq -r --arg g "$g" '.results[] | "| \($g) | \(.name) | \(.summary.time_wall_clock.mean * 100000 | round / 100) | \(.summary.time_wall_clock.stddev * 100000 | round / 100) |"' "$out/$g.json"
    done
    jq -r '"| first prompt | psh | \(.prompt_ms * 100 | round / 100) | |", "| key press redraw, 1,100 chars | psh | \(.redraw_ms * 1000 | round / 1000) | |"' "$out/summary.json"
}

check() {
    fail=0
    for entry in prompt_ms:100 redraw_ms:16; do
        key=${entry%:*}
        budget=${entry#*:}
        now=$(jq ".$key" "$out/summary.json")
        was=$(jq ".$key" bench/baseline.json)
        echo "$key: $now ms (baseline $was, budget $budget)"
        awk -v n="$now" -v w="$was" -v b="$budget" 'BEGIN { exit !(n > w * 1.2 + 0.2 || n > b) }' && { echo "bench: $key too slow" >&2; fail=1; }
    done
    exit $fail
}

case ${1:-} in
run) run ;;
check) check ;;
*) echo "usage: bench/bench.sh run|check" >&2; exit 2 ;;
esac
