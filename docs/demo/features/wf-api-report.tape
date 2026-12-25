# Records docs/demo/features/wf-api-report.gif: a workflow: JSON from an API, filtered and sorted, saved as CSV, then summed with SQL.
# Run from the repo root: make demos TAPES=docs/demo/features/wf-api-report.tape

Output docs/demo/features/wf-api-report.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf '%s\n' '{"items":[' '{"repo":"pumice","stars":120,"lang":"Rust","open_issues":7},' '{"repo":"quarry","stars":45,"lang":"Go","open_issues":2},' '{"repo":"shale","stars":80,"lang":"Rust","open_issues":11},' '{"repo":"lattice","stars":15,"lang":"QML","open_issues":0}]}' > repos.json` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "open repos.json |> get items |> where stars > 20 |> select repo lang stars |> sort-by stars -r" Enter Sleep 3000ms
Type "open repos.json |> get items |> to csv > repos.csv; cat repos.csv" Enter Sleep 2500ms
Ctrl+L
Type `open repos.csv |> sql "select lang, count(*) repos, sum(stars) stars, sum(open_issues) issues from it group by 1 order by 3 desc"` Enter Sleep 3500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
