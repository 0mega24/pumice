# Records docs/demo/features/sql-sqlite.gif: A SQLite database meets |>: sqlite3 -json reads it, and psh groups, sorts and writes CSV.
# Run from the repo root: make demos TAPES=docs/demo/features/sql-sqlite.tape

Output docs/demo/features/sql-sqlite.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `sqlite3 shop.db "create table orders(id integer, customer text, amount real); insert into orders values (1,'ann',30.5),(2,'bob',12),(3,'ann',99.9),(4,'cy',5),(5,'bob',41);" ` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `sqlite3 -json shop.db "select * from orders" |> from json` Enter Sleep 3000ms
Ctrl+L
Type `sqlite3 -json shop.db "select * from orders" |> from json |> sql "select customer, round(sum(amount), 2) spent from it group by 1 order by 2 desc"` Enter Sleep 3500ms
Type `sqlite3 -json shop.db "select * from orders" |> from json |> where amount > 20 |> to csv > big.csv; cat big.csv` Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
