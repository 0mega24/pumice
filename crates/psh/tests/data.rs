//! Tests of the `|>` pipeline in a psh built with `data`.

#![cfg(test)]
#![cfg(feature = "data")]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{Pty, Row, TempDir, check_rows, run_limited, stderr, stdout};

#[test]
fn a_stage_name_that_needs_too_much_stack_is_an_error() {
    let sum = format!("$({}1{})", "(".repeat(190), ")".repeat(190));
    let out = run_limited("-Ss 256", &format!("echo 1 |> from{sum} jsonl\necho no"));
    let err = stderr(&out);
    assert!(err.ends_with("psh: recursion too deep\n") && err.lines().count() == 1, "{err}");
    assert_eq!((out.status.code(), &*stdout(&out)), (Some(1), ""));
}

#[test]
#[expect(clippy::too_many_lines, reason = "one table of rows")]
fn data_rows() {
    const ROWS: &[Row] = &[
        // JSON in, JSON lines into a pipe; the keys keep their order.
        (r#"echo '[{"b":1,"a":2},[3]]' |> from json"#, "{\"b\":1,\"a\":2}\n[3]\n", 0, ""),
        (r#"echo '{"a":1}' |> from json"#, "{\"a\":1}\n", 0, ""),
        (r#"printf '{"a":1}\n\n"x"\n' |> from jsonl"#, "{\"a\":1}\n\"x\"\n", 0, ""),
        (r#"printf '{"a":1}\n2\n' |> from jsonl |> to json"#, "[{\"a\":1},2]\n", 0, ""),
        (r"echo '[1,[2]]' |> from json |> to jsonl", "1\n[2]\n", 0, ""),
        // Byte commands around data stages; more than a pipe holds does not block.
        (r"echo '[1]' |> from json |> to json | cat", "[1]\n", 0, ""),
        (r"seq 100000 |> from jsonl | tail -n 1", "100000\n", 0, ""),
        (r"seq 100000 | cat |> from jsonl |> tail -n 1", "100000\n", 0, ""),
        (r"echo raw |> cat", "raw\n", 0, ""),
        (
            r#"PSH_TEST_FORK_FAILS=1-99 "$0" -c 'echo | cat |> table; echo'"#,
            "",
            254,
            "fork: Resource",
        ),
        // A data name comes first after `|>` only.
        (r"from() { echo fn; }; echo 1 |> from jsonl; echo 1 | from", "1\nfn\n", 0, ""),
        // The stage runs in the shell: redirections and the expansions of its words.
        (r"echo 1 |> from ${f:=jsonl} > out; cat out; echo $f", "1\njsonl\n", 0, ""),
        (r"echo 1 |> from jsonl > out |> to json; cat out", "[]\n1\n", 0, ""),
        (r"shopt -s lastpipe; echo 1 |> from jsonl |> read x; echo $x", "1\n", 0, ""),
        // The name is found after its expansion, also after an assignment.
        (r#"f=from; echo 1 |> "$f" jsonl; c=cat; echo x |> $c"#, "1\nx\n", 0, ""),
        (r"echo 1 |> LANG=C from jsonl", "1\n", 0, ""),
        (r"echo 1 |> table --themes", "default\n", 0, ""),
        (r"echo 2 >f; echo 1 |> from json <f", "2\n", 0, ""),
        // The commands before a data command keep their statuses.
        (r"set -o pipefail; false | env printf 1 |> from jsonl; echo $?", "1\n1\n", 0, ""),
        (r"set -eo pipefail; false | env printf 1 |> from jsonl; echo no", "1\n", 1, ""),
        // Errors, and the status of the pipeline.
        (r"echo '{' |> from json; echo $?", "1\n", 0, "psh: line 1: from json: EOF"),
        (r"printf '1\nx\n' |> from jsonl", "", 1, "from jsonl: line 2: expected value"),
        (r"echo 1 |> from jsonl |> top-lua; echo $?", "127\n", 0, "top-lua"),
        (
            r"echo 1 |> from yaml",
            "",
            1,
            "from yaml: unknown format; use json, jsonl, csv, ssv or tsv",
        ),
        (r"echo 1 |> to ssv", "", 1, "to ssv: unknown format; use json, jsonl, csv, tsv or md"),
        (r"echo 1 |> to", "", 1, "to: needs one format: json, jsonl, csv, tsv or md"),
        (r"echo 1 |> to json", "", 1, "to json: the input is not data"),
        (r"echo x |> from json |> to jsonl; echo $?", "0\n", 0, "from json"),
        (r"set -o pipefail; echo x |> from json |> to jsonl; echo $?", "1\n", 0, "from json"),
        (r"set -o pipefail; false |> from jsonl; echo $?", "1\n", 0, ""),
        (r"echo 1 |> from jsonl |> false; echo $?", "1\n", 0, ""),
        (r"! echo x |> from json; echo $?", "0\n", 0, "from json"),
        (r"set -e; echo x |> from json; echo no", "", 1, "from json"),
        (r"set -e; echo x |> from json |> cat; echo yes", "yes\n", 0, "from json"),
        // CSV: quotes, a quoted newline, a short record, empty and repeated header names.
        (
            r#"printf 'a,b\n"x,y","say ""hi"""\n"two\nlines"\n' |> from csv"#,
            "{\"a\":\"x,y\",\"b\":\"say \\\"hi\\\"\"}\n{\"a\":\"two\\nlines\",\"b\":null}\n",
            0,
            "",
        ),
        (
            r"printf 'a,,a,a_3\n1,2,3,4\n' |> from csv",
            "{\"a\":1,\"column2\":2,\"a_3\":3,\"a_3_4\":4}\n",
            0,
            "",
        ),
        (r"printf '' |> from csv", "", 0, ""),
        // The line of an error counts empty lines and CRLF ends.
        (
            r"printf 'a,b\r\n\r\n1,2,3\r\n' |> from csv",
            "",
            1,
            "psh: line 1: from csv: line 3: 3 fields, but the header has 2",
        ),
        (r"printf 'a\n\377\n' |> from csv", "", 1, "from csv: line 2: invalid UTF-8"),
        // The number rule.
        (
            r#"printf 'i,f,e,p,h,s,n,big,z\n-7,2.5,1e3,+1,0x10,"",NaN,99999999999999999999,007\n' |> from csv"#,
            "{\"i\":-7,\"f\":2.5,\"e\":1000.0,\"p\":\"+1\",\"h\":\"0x10\",\"s\":\"\",\"n\":\"NaN\",\"big\":\"99999999999999999999\",\"z\":\"007\"}\n",
            0,
            "",
        ),
        // A quote that never closes is an error; a quote inside a field is text.
        (r#"printf 'a\n1\n"x""\n2\n' |> from csv"#, "", 1, "from csv: line 3: unclosed quote"),
        (r#"printf 'a,b\n5" x,"y"""' |> from csv"#, "{\"a\":\"5\\\" x\",\"b\":\"y\\\"\"}\n", 0, ""),
        // TSV has no quotes: a BOM, CRLF ends, an unknown escape and a short line.
        (
            r#"printf '\357\273\277a\tb\r\n"x\\q\t\r\n1\n' |> from tsv"#,
            "{\"a\":\"\\\"x\\\\q\",\"b\":\"\"}\n{\"a\":1,\"b\":null}\n",
            0,
            "",
        ),
        (
            r"printf 'a\n1\t2\n' |> from tsv",
            "",
            1,
            "from tsv: line 2: 2 fields, but the header has 1",
        ),
        // `to tsv |> from tsv` keeps each text, also an empty one that is alone on its line.
        (
            r#"printf %s '[{"a\t":"x\r\ny"},{"a\t":"\"q"},{"a\t":"\\t\\"},{"a\t":""}]' |> from json |> to tsv |> from tsv"#,
            "{\"a\\t\":\"x\\r\\ny\"}\n{\"a\\t\":\"\\\"q\"}\n{\"a\\t\":\"\\\\t\\\\\"}\n{\"a\\t\":\"\"}\n",
            0,
            "",
        ),
        // SSV, as `ps aux` writes: the last column keeps its spaces.
        (
            r"printf '\nUSER  PID %%CPU COMMAND\nroot    1  0.5 init  --log  \n\n me 42 12 sh -c x\nme 7\n' |> from ssv -m 1",
            "{\"USER\":\"root\",\"PID\":1,\"%CPU\":0.5,\"COMMAND\":\"init  --log\"}\n\
             {\"USER\":\"me\",\"PID\":42,\"%CPU\":12,\"COMMAND\":\"sh -c x\"}\n\
             {\"USER\":\"me\",\"PID\":7,\"%CPU\":null,\"COMMAND\":null}\n",
            0,
            "",
        ),
        (r"printf 'a\n\377\n' |> from ssv", "", 1, "from ssv: line 2: invalid UTF-8"),
        // Two spaces or a tab end a column; the header names stay as they are written.
        (
            r"printf 'Name  Full Name  nOtE\nab c  Ann Lee  x   y\nd\te f\n' |> from ssv",
            "{\"Name\":\"ab c\",\"Full Name\":\"Ann Lee\",\"nOtE\":\"x   y\"}\n\
             {\"Name\":\"d\",\"Full Name\":\"e f\",\"nOtE\":null}\n",
            0,
            "",
        ),
        (
            r"printf 'a   b\n1  2   3   4\n5 \t6\n' |> from ssv --minimum-spaces 3",
            "{\"a\":\"1  2\",\"b\":\"3   4\"}\n{\"a\":5,\"b\":6}\n",
            0,
            "",
        ),
        // Aligned: the lines are cut where the names start, also an empty cell and a short line.
        (
            r"printf 'Filesystem  Size  Mounted on\n/dev/sda1   50G   /\ntmpfs             /run/a b\n\nx\n' |> from ssv -a",
            "{\"Filesystem\":\"/dev/sda1\",\"Size\":\"50G\",\"Mounted on\":\"/\"}\n\
             {\"Filesystem\":\"tmpfs\",\"Size\":\"\",\"Mounted on\":\"/run/a b\"}\n\
             {\"Filesystem\":\"x\",\"Size\":null,\"Mounted on\":null}\n",
            0,
            "",
        ),
        // `df -h` as it writes: a value can be wider than its name, and `Mounted on` is one name.
        (
            r"printf 'Filesystem      Size  Used Avail Use%% Mounted on\n/dev/sda2       511G  342G  168G  68%% /\n/dev/sda1      1022M   67M  956M   7%% /boot\n/dev/sdb        128G  4.4G  122G   4%% /home\n' |> from ssv -a",
            "{\"Filesystem\":\"/dev/sda2\",\"Size\":\"511G\",\"Used\":\"342G\",\"Avail\":\"168G\",\"Use%\":\"68%\",\"Mounted on\":\"/\"}\n\
             {\"Filesystem\":\"/dev/sda1\",\"Size\":\"1022M\",\"Used\":\"67M\",\"Avail\":\"956M\",\"Use%\":\"7%\",\"Mounted on\":\"/boot\"}\n\
             {\"Filesystem\":\"/dev/sdb\",\"Size\":\"128G\",\"Used\":\"4.4G\",\"Avail\":\"122G\",\"Use%\":\"4%\",\"Mounted on\":\"/home\"}\n",
            0,
            "",
        ),
        // `ps`: right-aligned numbers start before their name, and the last column keeps the rest.
        (
            r"printf '    PID COMMAND           RSS\n      1 systemd         16960\n  12345 pool_workqueue_     0\n' |> from ssv -a",
            "{\"PID\":1,\"COMMAND\":\"systemd\",\"RSS\":16960}\n\
             {\"PID\":12345,\"COMMAND\":\"pool_workqueue_\",\"RSS\":0}\n",
            0,
            "",
        ),
        // `lsblk`: tree characters in the first column, and a line that continues the last one.
        (
            r"printf 'NAME   MAJ:MIN RM SIZE RO TYPE MOUNTPOINTS\nsda      8:0    0 256G  0 disk \n├─sda1   8:1    0   1G  0 part /boot\n└─sda2   8:2    0 255G  0 part /srv\n                               /nix/store\n' |> from ssv -a",
            "{\"NAME\":\"sda\",\"MAJ:MIN\":\"8:0\",\"RM\":0,\"SIZE\":\"256G\",\"RO\":0,\"TYPE\":\"disk\",\"MOUNTPOINTS\":null}\n\
             {\"NAME\":\"├─sda1\",\"MAJ:MIN\":\"8:1\",\"RM\":0,\"SIZE\":\"1G\",\"RO\":0,\"TYPE\":\"part\",\"MOUNTPOINTS\":\"/boot\"}\n\
             {\"NAME\":\"└─sda2\",\"MAJ:MIN\":\"8:2\",\"RM\":0,\"SIZE\":\"255G\",\"RO\":0,\"TYPE\":\"part\",\"MOUNTPOINTS\":\"/srv\"}\n\
             {\"NAME\":\"\",\"MAJ:MIN\":\"\",\"RM\":\"\",\"SIZE\":\"\",\"RO\":\"\",\"TYPE\":\"\",\"MOUNTPOINTS\":\"/nix/store\"}\n",
            0,
            "",
        ),
        // A header alone and no input give no rows.
        (r"printf 'A  B\n' |> from ssv -a |> to json", "[]\n", 0, ""),
        (r"printf '' |> from ssv -a |> to json", "[]\n", 0, ""),
        // A column that is empty in each line stays one: two blanks part its name.
        (
            r"printf 'CONTAINER ID   IMAGE     STATUS       PORTS     NAMES\nf3a1c2d4e5b6   nginx     Up 2 hours             web\n' |> from ssv -a",
            "{\"CONTAINER ID\":\"f3a1c2d4e5b6\",\"IMAGE\":\"nginx\",\"STATUS\":\"Up 2 hours\",\"PORTS\":\"\",\"NAMES\":\"web\"}\n",
            0,
            "",
        ),
        // An empty column past the end of each line leaves the one before it.
        (
            r"printf 'ID NAME   NOTE\n1  bob\n' |> from ssv -a",
            "{\"ID\":1,\"NAME\":\"bob\",\"NOTE\":null}\n",
            0,
            "",
        ),
        // The positions are characters; the first column starts at the start of its line.
        (
            r"printf '  A  B\néé1  x  y\n' |> from ssv --aligned-columns",
            "{\"A\":\"éé1\",\"B\":\"x  y\"}\n",
            0,
            "",
        ),
        (
            r"printf 'a b  1\nc  2  3\nd\n' |> from ssv -n",
            "{\"column0\":\"a b\",\"column1\":1}\n{\"column0\":\"c\",\"column1\":\"2  3\"}\n\
             {\"column0\":\"d\",\"column1\":null}\n",
            0,
            "",
        ),
        (
            r"printf 'a   1\nbb  2 3\n' |> from ssv --noheaders -a",
            "{\"column0\":\"a\",\"column1\":1}\n{\"column0\":\"bb\",\"column1\":\"2 3\"}\n",
            0,
            "",
        ),
        (
            r"for o in '-m 0' '-m x' -m -x; do echo a |> from ssv $o; echo $?; done",
            "2\n2\n2\n2\n",
            0,
            "from ssv: usage: from ssv [-m count] [-a] [-n]",
        ),
        // CSV and TSV out: the union of the keys, `null`, nested values, quotes and escapes.
        (
            r#"printf %s '[{"a":1,"b":null},{"c":{"d":[1,true]},"a":"x,\"y\""},"s"]' |> from json |> to csv"#,
            "a,b,c,value\n1,,,\n\"x,\"\"y\"\"\",,\"{\"\"d\"\":[1,true]}\",\n,,,s\n",
            0,
            "",
        ),
        (
            r#"printf %s '{"a":"t\tn\n\\","b\t":"\"q\""}' |> from json |> to tsv"#,
            "a\tb\\t\nt\\tn\\n\\\\\t\"q\"\n",
            0,
            "",
        ),
        (r"echo '[]' |> from json |> to csv", "", 0, ""),
        // An empty field alone is not an empty line, which a reader skips.
        (r"echo '[null]' |> from json |> to csv", "value\n\"\"\n", 0, ""),
        (r#"printf 'a,b\n1,"x,y"\n,z\n' |> from csv |> to csv"#, "a,b\n1,\"x,y\"\n,z\n", 0, ""),
        // `where` reads its comparison with no quotes.
        (
            r"printf 'USER %%CPU %%MEM\na 20 1\nb 5 9\nc 30 3\nd 11 2\n' |> from ssv -m 1 |> where %CPU > 10 |> sort-by %MEM -r |> first 2",
            "{\"USER\":\"c\",\"%CPU\":30,\"%MEM\":3}\n{\"USER\":\"d\",\"%CPU\":11,\"%MEM\":2}\n",
            0,
            "",
        ),
        (
            r"printf 'region,total,note\nn,120,x\ns,7,y\n' >sales.csv; open sales.csv |> select region total |> where total >= 100",
            "{\"region\":\"n\",\"total\":120}\n",
            0,
            "",
        ),
        (
            r#"printf '{"level":"%s"}\n' error info error |> from jsonl |> where level == error |> length"#,
            "2\n",
            0,
            "",
        ),
        (
            r#"echo '{"servers":["a","b"]}' >c.json; open c.json |> get servers"#,
            "\"a\"\n\"b\"\n",
            0,
            "",
        ),
        // `where`: each operator on numbers.
        (
            r#"printf '{"n":%s}\n' 1 2 3 >f.jsonl; for op in '<' '<=' '>' '>=' == '!='; do echo "$op" $(open f.jsonl |> where n "$op" 2.0 |> get n); done"#,
            "< 1\n<= 1 2\n> 3\n>= 2 3\n== 2\n!= 1 3\n",
            0,
            "",
        ),
        // A number cell and a number value compare as numbers, all else as text by its bytes.
        (
            r#"echo '[{"v":2},{"v":10},{"v":"9"},{"v":"10"}]' |> from json |> where v > 2"#,
            "{\"v\":10}\n{\"v\":\"9\"}\n",
            0,
            "",
        ),
        (
            r#"printf '{"s":"%s"}\n' b B a10 a9 |> from jsonl |> where s < a9 |> get s"#,
            "\"B\"\n\"a10\"\n",
            0,
            "",
        ),
        (
            r#"echo '[{"c":"007"},{"c":7},{"c":true},{"c":[1]}]' >f.json; for v in 007 7 true '[1]'; do open f.json |> where c == $v; done; open f.json |> where c == 7x |> length"#,
            "{\"c\":\"007\"}\n{\"c\":7}\n{\"c\":true}\n{\"c\":[1]}\n0\n",
            0,
            "",
        ),
        // A missing column and `null` differ from each value and have no order.
        (
            r#"echo '[{"a":null},{"b":1},{"a":1}]' >f.json; for op in == '<' '>' '<=' '>=' '!='; do echo "$op" $(open f.json |> where a "$op" null |> to json); done"#,
            "== []\n< [{\"a\":1}]\n> []\n<= [{\"a\":1}]\n>= []\n!= [{\"a\":null},{\"b\":1},{\"a\":1}]\n",
            0,
            "",
        ),
        (
            r"echo x |> where a>=1; echo *",
            "*\n",
            0,
            "where: the input is not data; read it with `from` first",
        ),
        (
            r#"echo '[{"a":1},2]' |> from json |> where a == 1"#,
            "",
            1,
            "psh: line 1: where: row 2 is not an object",
        ),
        (
            r"echo 1 |> from json |> where a",
            "",
            2,
            "where: usage: where column ==|!=|<|>|<=|>= value",
        ),
        (r"echo 1 |> from json |> where a '~' 1", "", 2, "where: usage: where"),
        (r"echo 1 |> from json |> where a == 1 and", "", 2, "where: usage: where"),
        // `select`: the order of the operands; a missing key is `null`.
        (
            r#"echo '[{"a":1,"b":2,"c":3},{"c":4}]' |> from json |> select c a"#,
            "{\"c\":3,\"a\":1}\n{\"c\":4,\"a\":null}\n",
            0,
            "",
        ),
        (r#"echo '{"a":1}' |> from json |> select a |> to json"#, "[{\"a\":1}]\n", 0, ""),
        (r"echo '[[1]]' |> from json |> select a", "", 1, "select: row 1 is not an object"),
        (r"echo 1 |> from json |> select", "", 2, "select: usage: select column..."),
        // `sort-by`: numbers, then text, then `null` and no value, also with `-r`; stable.
        (
            r#"echo '[{"k":"b","i":1},{"k":10,"i":2},{"i":3},{"k":"B","i":4},{"k":2.5,"i":5},{"k":null,"i":6},{"k":10,"i":7}]' >f.json; open f.json |> sort-by k |> get i |> to json; open f.json |> sort-by k -r |> get i |> to json"#,
            "[5,2,7,4,1,3,6]\n[1,4,2,7,5,3,6]\n",
            0,
            "",
        ),
        // Large numbers keep their order, also beside a float that rounds to the same value.
        (
            r#"echo '[{"n":9007199254740993},{"n":9007199254740992.0},{"n":18446744073709551615},{"n":9007199254740992},{"n":-1}]' |> from json |> sort-by n |> get n |> to json"#,
            "[-1,9007199254740992.0,9007199254740992,9007199254740993,18446744073709551615]\n",
            0,
            "",
        ),
        (r"echo 1 |> from json |> sort-by", "", 2, "sort-by: usage: sort-by column [-r]"),
        (r"echo 1 |> from json |> sort-by a -x", "", 2, "sort-by: usage: sort-by"),
        // `first` and `last`: a list, also of one row and past the end.
        (
            r#"echo '[1,2,3]' >f.json; for c in first 'first 2' 'first 9' 'first 0' last 'last 2' 'last 9'; do open f.json |> ${c% *} ${c#"${c% *}"} |> to json; done"#,
            "[1]\n[1,2]\n[1,2,3]\n[]\n[3]\n[2,3]\n[1,2,3]\n",
            0,
            "",
        ),
        (r#"echo '{"a":1}' |> from json |> last |> to json"#, "[{\"a\":1}]\n", 0, ""),
        (r"echo 1 |> from json |> first -1", "", 2, "first: usage: first [count]"),
        (r"echo 1 |> from json |> last 1 2", "", 2, "last: usage: last [count]"),
        // `get`: a list gives a list, an object its value.
        (r#"echo '[{"a":1},{}]' |> from json |> get a |> to json"#, "[1,null]\n", 0, ""),
        (r#"echo '{"b":1}' |> from json |> get a"#, "null\n", 0, ""),
        (r"echo 1 |> from json |> get a", "", 1, "get: row 1 is not an object"),
        (r"echo 1 |> from json |> get", "", 2, "get: usage: get column"),
        // `length`.
        (
            r#"for v in '[1,2,3]' '[]' '{"a":1,"b":2}' '"ab"'; do echo "$v" |> from json |> length; done"#,
            "3\n0\n1\n1\n",
            0,
            "",
        ),
        (r"echo 1 |> from json |> length x", "", 2, "length: usage: length"),
        // `open`: the format of each extension, also after `|>`, where it reads no input.
        (
            r#"echo 1 >f.json; echo '[2]' >f.jsonl; echo 3 >f.ndjson; printf 'a\n4\n' >f.csv; printf 'a\n5\n' >'f g.tsv'; for f in f*; do 'open' "$f" |> to jsonl; done; echo x |> open f.json"#,
            "{\"a\":5}\n{\"a\":4}\n1\n[2]\n3\n1\n",
            0,
            "",
        ),
        (
            r"set -o pipefail; open f.yaml |> length; echo $?",
            "0\n1\n",
            0,
            "psh: line 1: open: f.yaml: unknown extension; use .json, .jsonl, .ndjson, .csv or .tsv",
        ),
        (
            r"set -e; open no.json |> length; echo yes",
            "0\nyes\n",
            0,
            "open: no.json: No such file or directory",
        ),
        (r"echo '{' >f.json; set -o pipefail; open f.json |> cat", "", 1, "open: f.json: EOF"),
        (r"open |> cat", "", 0, "open: usage: open file"),
        (r"set -o pipefail; open a b |> cat", "", 2, "open: usage: open file"),
        // `open` is the program on `PATH` unless a `|>` follows it as the first command.
        (
            r#"printf '#!/bin/sh\necho program "$@"\n' >open; chmod +x open; PATH=$PWD:$PATH; open a; open b | cat |> cat; echo | open c |> cat; command open d |> cat"#,
            "program a\nprogram b\nprogram c\nprogram d\n",
            0,
            "",
        ),
        // `sql`: the table `it`, the names of the statement, and the types of the cells.
        (
            r#"printf 'region,total\nEU,10\nUS,5\nEU,2.5\n' >s.csv; open s.csv |> sql "select region, sum(total) as total from it group by 1""#,
            "{\"region\":\"EU\",\"total\":12.5}\n{\"region\":\"US\",\"total\":5}\n",
            0,
            "",
        ),
        (
            r#"printf 'USER %%CPU\na 20\nb 5\n' |> from ssv -m 1 |> sql 'select USER from it where "%CPU" > 10'"#,
            "{\"USER\":\"a\"}\n",
            0,
            "",
        ),
        (
            r#"echo '[{"a":1},{"b":2}]' |> from json |> sql "select a, b from it order by coalesce(a, 9)""#,
            "{\"a\":1,\"b\":null}\n{\"a\":null,\"b\":2}\n",
            0,
            "",
        ),
        (
            r#"echo '[3,4]' |> from json |> sql "select value from it""#,
            "{\"value\":3}\n{\"value\":4}\n",
            0,
            "",
        ),
        (
            r#"echo '[{"t":["eu","us"]},{"t":{"k":1}}]' |> from json |> sql "select json_extract(t, '\$[0]') as f, json_extract(t, '\$.k') as k from it""#,
            "{\"f\":\"eu\",\"k\":null}\n{\"f\":null,\"k\":1}\n",
            0,
            "",
        ),
        (
            r#"echo '[{"b":true,"f":false,"big":18446744073709551615}]' |> from json |> sql "select b, f, typeof(big) as t, big > 1e19 as huge from it""#,
            "{\"b\":1,\"f\":0,\"t\":\"real\",\"huge\":1}\n",
            0,
            "",
        ),
        (r#"printf '' |> from csv |> sql "select 1 as x""#, "{\"x\":1}\n", 0, ""),
        // `sql` refuses a second statement, a write, a file, and a BLOB; an error gives no values.
        (r#"echo '[{"a":1}]' |> from json |> sql "select 1; select 2""#, "", 1, "sql: "),
        (r#"echo '[{"a":1}]' |> from json |> sql "insert into it values (2)""#, "", 1, "sql: "),
        (
            r#"echo '[{"a":1}]' |> from json |> sql "attach 'x.db' as x"; test -e x.db || echo none"#,
            "none\n",
            0,
            "sql: ",
        ),
        (
            r#"echo '[{"a":1}]' |> from json |> sql "vacuum into 'x.db'"; test -e x.db || echo none"#,
            "none\n",
            0,
            "sql: ",
        ),
        (r#"echo '[{"a":1}]' |> from json |> sql "select x'00' as b""#, "", 1, "name: b"),
        (r#"echo '[{"a":1}]' |> from json |> sql "sel 1" |> cat"#, "", 0, "sql: "),
        // `sql`: a pragma is refused at prepare, also after a first statement, and changes nothing.
        (
            r#"j='[{"a":1}]'; for p in 'pragma hard_heap_limit=1' 'select 1; pragma hard_heap_limit=1' 'pragma temp_store_directory=\"/x\"'; do echo "$j" |> from json |> sql "$p"; done; echo "$j" |> from json |> sql "select a from it""#,
            "{\"a\":1}\n",
            0,
            "sql: ",
        ),
        // `sql` takes a tail of comments; it refuses names that differ only in case.
        (r#"echo '[{"a":1}]' |> from json |> sql "select 1 as x; -- c""#, "{\"x\":1}\n", 0, ""),
        (
            r#"echo '[{"A":1,"a":2}]' |> from json |> sql "select 1""#,
            "",
            1,
            "sql: columns \"A\" and \"a\" differ only in case",
        ),
        (
            r#"echo '[{"value":1},2]' |> from json |> sql "select 1""#,
            "",
            1,
            "sql: columns \"value\" and \"value\" differ only in case",
        ),
        (r"echo 1 |> from json |> sql", "", 2, "sql: usage: sql statement"),
        (r"echo 1 |> from json |> sql a b", "", 2, "sql: usage: sql statement"),
        // `to md`: `|` and newlines in cells, numbers right-aligned, no index, nothing cut.
        (
            r#"printf '%s' '[{"a":1,"b":"x|y","c":"l1\nl2"}]' |> from json |> to md"#,
            "| a | b    | c        |\n|--:|------|----------|\n| 1 | x\\|y | l1<br>l2 |\n",
            0,
            "",
        ),
        (r"echo '[]' |> from json |> to md", "", 0, ""),
        // A column of numbers ignores null; a column with text and numbers stays left; a key with a newline.
        (
            r#"echo '[{"n":null},{"n":12}]' |> from json |> to md"#,
            "| n  |\n|---:|\n|    |\n| 12 |\n",
            0,
            "",
        ),
        (
            r#"echo '[{"n":"a"},{"n":1}]' |> from json |> to md"#,
            "| n |\n|---|\n| a |\n| 1 |\n",
            0,
            "",
        ),
        (
            r#"printf '%s' '[{"a\nb":1}]' |> from json |> to md"#,
            "| a<br>b |\n|-------:|\n|      1 |\n",
            0,
            "",
        ),
        // A whole number in `modified` or `when` shows as an age in a table only; other columns and
        // other formats keep the number.
        (
            r#"echo '[{"modified":0,"size":0}]' |> from json |> table -b ascii"#,
            "+---+------------+------+\n| # | modified   | size |\n+---+------------+------+\n| 0 | 1970-01-01 |    0 |\n+---+------------+------+\n",
            0,
            "",
        ),
        (r#"echo '[{"modified":0}]' |> from json |> to json"#, "[{\"modified\":0}]\n", 0, ""),
        // `table` writes a table to a pipe too, with no color and no cut; its options are for one call.
        (
            r#"echo '[{"a":1,"b":"x"}]' |> from json |> table -b ascii"#,
            "+---+---+---+\n| # | a | b |\n+---+---+---+\n| 0 | 1 | x |\n+---+---+---+\n",
            0,
            "",
        ),
        (r#"echo '[{"a":1}]' |> from json |> table --no-index -b none | cat"#, " a \n 1 \n", 0, ""),
        (r#"echo '[{"a":1}]' |> from json |> table -I -i -b none"#, " #  a \n 0  1 \n", 0, ""),
        (
            r#"echo '[{"l":[1,2]}]' |> from json |> table -I -b ascii -e"#,
            "+-------+\n| l     |\n+-------+\n| [1,2] |\n+-------+\n",
            0,
            "",
        ),
        (
            r#"echo '[{"l":[1,2]}]' |> from json |> table --expand -I -b ascii -w 12"#,
            "+-------+\n| l     |\n+-------+\n| [1,2] |\n+-------+\n",
            0,
            "",
        ),
        (
            r#"echo '[{"s":"abcdefghijklmnopqrstuvwxyz"}]' |> from json |> table -I -b ascii -w 14"#,
            "+------------+\n| s          |\n+------------+\n| abcdefghi\u{2026} |\n+------------+\n",
            0,
            "",
        ),
        (
            r"echo '[1]' |> from json |> table -w 5",
            "",
            1,
            "table: no room for a table in 5 columns",
        ),
        (r"echo 1 |> table", "", 1, "table: the input is not data"),
        (r"echo '[1]' |> from json |> table -x", "", 2, "table: usage: table"),
        (r"echo '[1]' |> from json |> table -b", "", 2, "table: usage: table"),
        (r"echo '[1]' |> from json |> table -b nope", "", 2, "table: usage: table"),
        (r"echo '[1]' |> from json |> table -w x", "", 2, "table: usage: table"),
        (r"echo '[1]' |> from json |> table extra", "", 2, "table: usage: table"),
        // `ls`: a row for each entry, sorted; `-a` adds the dot names; a file gives its own row.
        (
            r"mkdir d; echo hi >f; : >.h; ls |> select name type",
            "{\"name\":\"d\",\"type\":\"dir\"}\n{\"name\":\"f\",\"type\":\"file\"}\n",
            0,
            "",
        ),
        (r"mkdir d; : >.h; ls -a |> get name", "\".h\"\n\"d\"\n", 0, ""),
        (
            r"echo hi >f; chmod 640 f; ls f |> select name size mode",
            "{\"name\":\"f\",\"size\":3,\"mode\":\"rw-r-----\"}\n",
            0,
            "",
        ),
        (
            r"mkdir d; echo hi >f; ls |> where type == dir |> get name; ln -s f l; ls l |> get type",
            "\"d\"\n\"link\"\n",
            0,
            "",
        ),
        (r"ls nope |> length", "0\n", 0, "ls: nope: No such file or directory"),
        (r"ls -x |> length; echo $?", "0\n0\n", 0, "ls: usage: ls [-a] [path...]"),
        // A source beats a function or an alias of its name before `|>`; `command` reaches the program.
        (
            r"ls() { echo fn; }; mkdir d; echo hi >f; ls |> get name; ls; command ls |> from ssv",
            "\"d\"\n\"f\"\nfn\n{\"d\":\"f\"}\n",
            0,
            "",
        ),
        ("alias ls='echo al'\necho hi >f\nls |> get name\nls", "\"f\"\nal\n", 0, ""),
        (r"echo hi >f; echo x |> ls", "f\n", 0, ""),
        // `ps`, `env` and `history`.
        (r"ps |> where pid == $$ |> select name", "{\"name\":\"psh\"}\n", 0, ""),
        (r"ps |> where ppid == 99999999 |> length", "0\n", 0, ""),
        (r"export PSHTEST=a=b; env |> where name == PSHTEST |> get value", "\"a=b\"\n", 0, ""),
        // A source in a substitution of a data stage is the program.
        (r#"echo hi >f; ls |> where name == "$(ls)" |> length"#, "1\n", 0, ""),
        (
            r#"export XDG_DATA_HOME=$PWD/x; mkdir -p x/pumice
printf '{"cmd":"ls","cwd":"/","dur_ms":5,"exit":2,"sid":"s","t":1700000000999}\nnot json\n{"cmd":"b","sid":"s"}\n' >x/pumice/history
history |> select cmd cwd exit when ms"#,
            "{\"cmd\":\"ls\",\"cwd\":\"/\",\"exit\":2,\"when\":1700000000,\"ms\":5}\n{\"cmd\":\"b\",\"cwd\":null,\"exit\":null,\"when\":null,\"ms\":null}\n",
            0,
            "",
        ),
        (r"XDG_DATA_HOME=/nope history |> length", "0\n", 0, ""),
        (r"set -o pipefail; history x |> length", "0\n", 2, "history: usage: history\n"),
        // `find` keeps the rows with a cell that holds the text; the rows stay as they were.
        (
            r#"echo '[{"name":"aa.txt","n":1},{"name":"baab.md","n":2},{"name":"AAup","n":3},{"name":"other","n":4}]' > f
cat f |> from json |> find aa |> get name
cat f |> from json |> find -s AA |> get name
cat f |> from json |> find --case-sensitive AA |> length
cat f |> from json |> find aa |> to json"#,
            "\"aa.txt\"\n\"baab.md\"\n\"AAup\"\n\"AAup\"\n1\n[{\"name\":\"aa.txt\",\"n\":1},{\"name\":\"baab.md\",\"n\":2},{\"name\":\"AAup\",\"n\":3}]\n",
            0,
            "",
        ),
        (r#"echo '["abc","xyz","ABX"]' |> from json |> find ab"#, "\"abc\"\n\"ABX\"\n", 0, ""),
        (
            r#"echo '[{"size":123},{"size":45}]' |> from json |> find 12 |> get size"#,
            "123\n",
            0,
            "",
        ),
        (r#"echo '[{"a":{"b":"x"},"c":true}]' |> from json |> find x |> length"#, "0\n", 0, ""),
        (r"echo '[1]' |> from json |> find", "", 2, "find: usage"),
    ];
    check_rows(&[], ROWS);
}

/// A source name before `|>` is not a call of the function of that name; `|` and `&` still are.
#[test]
fn guard_takes_a_row_source_before_data_pipe() {
    check_rows(
        &["-o", "guard"],
        &[
            (
                r#"ls() { ls -a "$@" |> select name; }; case $(command -v ls) in ls) echo defined;; esac"#,
                "defined\n",
                0,
                "",
            ),
            (
                "f() { f | f & }; case $(command -v f) in f) echo defined;; esac",
                "",
                0,
                "guard: fork-bomb",
            ),
            (
                "ls() { ls | ls & }; case $(command -v ls) in ls) echo defined;; esac",
                "",
                0,
                "guard: fork-bomb",
            ),
        ],
    );
}

/// `find` marks the match in the cells of a table on a terminal; the width is that of the text.
#[test]
fn find_marks_the_match_in_a_table() {
    let dir = TempDir::new();
    dir.file("f", br#"[{"s":"bar","n":12}]"#, 0o644);
    let mut pty = Pty::start(&dir);
    pty.expect("$ ");
    dir.file("s", b"TERM=xterm NO_COLOR= $PSH -c 'cat f |> from json |> find a'; echo end", 0o644);
    pty.send(". ./s\r");
    pty.expect("./s");
    pty.expect("\r\n");
    let want = "\x1b[2m╭───┬─────┬────╮\x1b[0m\n\
        \x1b[2m│\x1b[0m \x1b[1;35m#\x1b[0m \x1b[2m│\x1b[0m \x1b[1;35ms\x1b[0m   \
        \x1b[2m│\x1b[0m \x1b[1;35mn\x1b[0m  \x1b[2m│\x1b[0m\n\
        \x1b[2m├───┼─────┼────┤\x1b[0m\n\
        \x1b[2m│\x1b[0m \x1b[2m0\x1b[0m \x1b[2m│\x1b[0m b\x1b[1;31ma\x1b[0mr \
        \x1b[2m│\x1b[0m \x1b[36m12\x1b[0m \x1b[2m│\x1b[0m\n\
        \x1b[2m╰───┴─────┴────╯\x1b[0m\n"
        .replace('\n', "\r\n");
    assert_eq!(pty.expect("end\r\n"), want);
    assert_eq!(pty.finish(), 0);
}

/// A data command is a built-in for restricted mode: a refused expansion gives its status 1, and
/// the log has its line. Only a debug build takes the policy of a test folder.
#[cfg(feature = "test-hooks")]
#[test]
fn data_in_restricted_mode() {
    use common::{PSH, run_with, stderr, stdout};
    use std::os::unix::fs::PermissionsExt as _;
    use std::os::unix::{net::UnixDatagram, process::CommandExt as _};

    const REFUSED: &str = "psh: restricted: command substitution is not allowed";
    for (script, want_out, want_err, want_log) in [
        ("echo 1 |> from jsonl", "1\n", "", &["yes argv=echo 1", "yes argv=from jsonl"][..]),
        (
            r#"echo 1 |> from "$(echo jsonl)"; echo $?"#,
            "1\n",
            REFUSED,
            &["yes argv=echo 1", "yes argv=echo 1"],
        ),
        (r#"echo 1 |> "$(echo from)" jsonl; echo $?"#, "1\n", REFUSED, &["yes argv=echo 1"]),
        // `open` reads a listed file only.
        ("open ok.json |> length", "1\n", "", &["yes argv=open ok.json", "yes argv=length"]),
        // `ls` of a listed path; `ps` and `env` are refused; `history` has no file in this mode.
        ("ls ok.json |> length", "1\n", "", &["yes argv=ls ok.json", "yes argv=length"]),
        (
            "ls no.json |> length",
            "0\n",
            "psh: restricted: a read of no.json is not allowed",
            &["no argv=ls no.json", "yes argv=length"],
        ),
        (
            "ps |> length",
            "0\n",
            "psh: restricted: a read of the process list is not allowed",
            &["no argv=ps", "yes argv=length"],
        ),
        (
            "env |> length",
            "0\n",
            "psh: restricted: a read of the environment is not allowed",
            &["no argv=env", "yes argv=length"],
        ),
        ("history |> length", "0\n", "", &["yes argv=history", "yes argv=length"]),
        (
            "open no.json |> length",
            "0\n",
            "psh: restricted: a read of no.json is not allowed",
            &["no argv=open no.json", "yes argv=length"],
        ),
    ] {
        let dir = TempDir::new();
        let mode = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&dir.0, mode).expect("chmod");
        let policy = format!(
            "profile.p={{match={{}},pipes=true,paths={{read=['{}/ok.json']}},\
            layers={{landlock='off',seccomp='off',net=true,tmp='shared'}}}}",
            dir.0.display()
        );
        dir.file("restricted.toml", policy.as_bytes(), 0o644);
        dir.file("ok.json", b"1", 0o644);
        dir.file("no.json", b"1", 0o644);
        let socket = UnixDatagram::bind(dir.0.join("log")).expect("bind the log socket");
        socket.set_nonblocking(true).expect("nonblocking socket");
        let mut command = std::process::Command::new(PSH);
        command.arg0("rpsh").args(["-c", script]).env("PSH_TEST_POLICY_ROOT", &dir.0);
        let out = run_with(command.current_dir(&dir.0));
        assert_eq!(stdout(&out), want_out, "stdout of {script}: {}", stderr(&out));
        assert!(stderr(&out).contains(want_err), "stderr of {script}: {}", stderr(&out));
        let mut buffer = [0; 256];
        let next = || {
            let size = socket.recv(&mut buffer).ok()?;
            let line = String::from_utf8_lossy(&buffer[..size]);
            line.split_once(" allowed=").map(|(_, entry)| entry.to_owned())
        };
        let log: Vec<_> = std::iter::from_fn(next).collect();
        assert_eq!(log, want_log, "log of {script}");
    }
}

/// A table on a terminal: the columns of the terminal, the file `f`, a script that reads it, and
/// what the terminal shows. The editor's terminal is `dumb`, so a row with no `TERM` has no color.
#[test]
#[expect(clippy::too_many_lines, reason = "one table of rows")]
fn data_on_a_terminal() {
    const PS: &str = "USER   PID %CPU COMMAND\n\
                      a     4121 12.4 cargo\n\
                      a        1  0.0 init\n\
                      b     3310 31.0 firefox\n";
    const LONG: &str = r#"{"PID":4121,"COMMAND":"firefox-esr-long","%CPU":31.0}"#;
    const ONE: &str = r#"[{"s":"a","n":12}]"#;
    const SIZES: &str = r#"[{"n":"a","size":1258291}]"#;
    const BOOLS: &str = r#"[{"b":true,"l":[1],"s":"x"}]"#;
    for (cols, file, script, want) in [
        (
            80,
            PS,
            "TERM=xterm NO_COLOR=1; cat f |> from ssv -m 1 |> where %CPU > 10 |> select PID COMMAND %CPU",
            "╭───┬──────┬─────────┬──────╮\n\
             │ # │ PID  │ COMMAND │ %CPU │\n\
             ├───┼──────┼─────────┼──────┤\n\
             │ 0 │ 4121 │ cargo   │ 12.4 │\n\
             │ 1 │ 3310 │ firefox │ 31.0 │\n\
             ╰───┴──────┴─────────┴──────╯\n",
        ),
        // The default theme, in a script, which an empty `NO_COLOR` does not change.
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR= $PSH -c 'cat f |> from json'",
            "\x1b[2m╭───┬───┬────╮\x1b[0m\n\
             \x1b[2m│\x1b[0m \x1b[1;35m#\x1b[0m \x1b[2m│\x1b[0m \x1b[1;35ms\x1b[0m \
             \x1b[2m│\x1b[0m \x1b[1;35mn\x1b[0m  \x1b[2m│\x1b[0m\n\
             \x1b[2m├───┼───┼────┤\x1b[0m\n\
             \x1b[2m│\x1b[0m \x1b[2m0\x1b[0m \x1b[2m│\x1b[0m a \
             \x1b[2m│\x1b[0m \x1b[36m12\x1b[0m \x1b[2m│\x1b[0m\n\
             \x1b[2m╰───┴───┴────╯\x1b[0m\n",
        ),
        // `psh.theme`; an empty color is none.
        (
            80,
            ONE,
            r#"TERM=xterm NO_COLOR=; lua 'psh.theme{table_index="\27[4m", table_border=""}'; cat f |> from json"#,
            "╭───┬───┬────╮\n\
             │ \x1b[1;35m#\x1b[0m │ \x1b[1;35ms\x1b[0m │ \x1b[1;35mn\x1b[0m  │\n\
             ├───┼───┼────┤\n\
             │ \x1b[4m0\x1b[0m │ a │ \x1b[36m12\x1b[0m │\n\
             ╰───┴───┴────╯\n",
        ),
        // The options of `psh.table`, one on each row, and none with `NO_COLOR`.
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{border=\"light\"}'; cat f |> from json",
            "┌───┬───┬────┐\n\
             │ # │ s │ n  │\n\
             ├───┼───┼────┤\n\
             │ 0 │ a │ 12 │\n\
             └───┴───┴────┘\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{border=\"heavy\"}'; cat f |> from json",
            "┏━━━┳━━━┳━━━━┓\n\
             ┃ # ┃ s ┃ n  ┃\n\
             ┣━━━╋━━━╋━━━━┫\n\
             ┃ 0 ┃ a ┃ 12 ┃\n\
             ┗━━━┻━━━┻━━━━┛\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{border=\"ascii\"}'; cat f |> from json",
            "+---+---+----+\n\
             | # | s | n  |\n\
             +---+---+----+\n\
             | 0 | a | 12 |\n\
             +---+---+----+\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{border=\"markdown\", header_rule=false}'; cat f |> from json",
            "| # | s | n  |\n\
             |--:|---|---:|\n\
             | 0 | a | 12 |\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{border=\"none\"}'; cat f |> from json",
            " #  s  n  \n\
             \x200  a  12 \n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{index=false}'; cat f |> from json",
            "╭───┬────╮\n\
             │ s │ n  │\n\
             ├───┼────┤\n\
             │ a │ 12 │\n\
             ╰───┴────╯\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{header_rule=false}'; cat f |> from json",
            "╭───┬───┬────╮\n\
             │ # │ s │ n  │\n\
             │ 0 │ a │ 12 │\n\
             ╰───┴───┴────╯\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{padding=0}'; cat f |> from json",
            "╭─┬─┬──╮\n\
             │#│s│n │\n\
             ├─┼─┼──┤\n\
             │0│a│12│\n\
             ╰─┴─┴──╯\n",
        ),
        (
            80,
            ONE,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{padding=2}'; cat f |> from json",
            "╭─────┬─────┬──────╮\n\
             │  #  │  s  │  n   │\n\
             ├─────┼─────┼──────┤\n\
             │  0  │  a  │  12  │\n\
             ╰─────┴─────┴──────╯\n",
        ),
        (
            40,
            LONG,
            "TERM=xterm NO_COLOR=1; lua 'psh.table{border=\"ascii\", padding=2}'; cat f |> from json",
            "+-----+--------+--------------+--------+\n\
             |  #  |  PID   |  COMMAND     |  %CPU  |\n\
             +-----+--------+--------------+--------+\n\
             |  0  |  4121  |  firefox-e…  |  31.0  |\n\
             +-----+--------+--------------+--------+\n",
        ),
        (
            80,
            BOOLS,
            "TERM=xterm NO_COLOR=1; cat f |> from json",
            "╭───┬──────┬────────────────┬───╮\n\
             │ # │ b    │ l              │ s │\n\
             ├───┼──────┼────────────────┼───┤\n\
             │ 0 │ true │ [list 1 items] │ x │\n\
             ╰───┴──────┴────────────────┴───╯\n",
        ),
        // A `|` is escaped in markdown cells and names; a column is not cut below its minimum for
        // any border; no index and no keys give no table.
        (
            80,
            r#"[{"k|":"a|b"}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table{border="markdown", index=false}'; cat f |> from json"#,
            "| k\\|  |\n\
             |------|\n\
             | a\\|b |\n",
        ),
        (
            7,
            r#"[{"k":"abcdefghij"}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table{border="none", padding=0, index=false}'; cat f |> from json"#,
            // The editor ends its 7-column line with a CR.
            "\r\n…\n…\n",
        ),
        (80, "[{}]", "TERM=xterm NO_COLOR=1; lua 'psh.table{index=false}'; cat f |> from json", ""),
        (8, "[{}]", "TERM=xterm NO_COLOR=1; lua 'psh.table{index=false}'; cat f |> from json", ""),
        // Styles of a string, a bool and a nested cell; the others of the row are none.
        (
            80,
            BOOLS,
            r#"TERM=xterm NO_COLOR=; lua 'psh.theme{table_border="", table_index="", table_header="", table_string="\27[4m"}'; cat f |> from json"#,
            "╭───┬──────┬────────────────┬───╮\n\
             │ # │ b    │ l              │ s │\n\
             ├───┼──────┼────────────────┼───┤\n\
             │ 0 │ \x1b[36mtrue\x1b[0m │ \x1b[2m[list 1 items]\x1b[0m │ \x1b[4mx\x1b[0m │\n\
             ╰───┴──────┴────────────────┴───╯\n",
        ),
        // Values that are no objects, nested values, `null` and a missing key.
        (
            80,
            r#"[{"l":[1,2],"o":{"a":1},"z":null},{"l":[],"o":{}},"s"]"#,
            "cat f |> from json",
            "╭───┬────────────────┬───────────────────┬───┬───────╮\n\
             │ # │ l              │ o                 │ z │ value │\n\
             ├───┼────────────────┼───────────────────┼───┼───────┤\n\
             │ 0 │ [list 2 items] │ {record 1 fields} │   │       │\n\
             │ 1 │ [list 0 items] │ {record 0 fields} │   │       │\n\
             │ 2 │                │                   │   │ s     │\n\
             ╰───┴────────────────┴───────────────────┴───┴───────╯\n",
        ),
        // Too wide: the widest cell is cut first, then columns go from the right.
        (
            34,
            LONG,
            "cat f |> from json",
            "╭───┬──────┬──────────────┬──────╮\n\
             │ # │ PID  │ COMMAND      │ %CPU │\n\
             ├───┼──────┼──────────────┼──────┤\n\
             │ 0 │ 4121 │ firefox-esr… │ 31.0 │\n\
             ╰───┴──────┴──────────────┴──────╯\n",
        ),
        (
            24,
            LONG,
            "cat f |> from json",
            "╭───┬──────┬───╮\n\
             │ # │ PID  │ … │\n\
             ├───┼──────┼───┤\n\
             │ 0 │ 4121 │ … │\n\
             ╰───┴──────┴───╯\n",
        ),
        // A character of two columns that does not fit leaves a blank.
        (
            16,
            r#"[{"k":"日本語日本語"}]"#,
            "cat f |> from json",
            "╭───┬──────────╮\n\
             │ # │ k        │\n\
             ├───┼──────────┤\n\
             │ 0 │ 日本語…  │\n\
             ╰───┴──────────╯\n",
        ),
        (
            80,
            r#"[1,"\u001b[2J"]"#,
            "cat f |> from json",
            "╭───┬───────────╮\n\
             │ # │ value     │\n\
             ├───┼───────────┤\n\
             │ 0 │         1 │\n\
             │ 1 │ \\u{1b}[2J │\n\
             ╰───┴───────────╯\n",
        ),
        // Not even the index and `…` fit in 8 columns: the values, as a pipe gets them.
        (8, "[1]", "cat f |> from json", "1\n"),
        (
            9,
            "[1]",
            "cat f |> from json",
            "╭───┬───╮\n\
             │ # │ … │\n\
             ├───┼───┤\n\
             │ 0 │ … │\n\
             ╰───┴───╯\n",
        ),
        // JSON for a terminal has DEL and the C1 controls as escapes; a pipe gets it as it is.
        (
            8,
            r#"["\u007f\u009b\u001b"]"#,
            "cat f |> from json; cat f |> from json |> to jsonl; cat f |> from json |> to json; \
             cat f |> from json | cat",
            "\"\\u007f\\u009b\\u001b\"\n\
             \"\\u007f\\u009b\\u001b\"\n\
             [\n  \"\\u007f\\u009b\\u001b\"\n]\n\
             \"\u{7f}\u{9b}\\u001b\"\n",
        ),
        // CSV and TSV for a terminal have the controls as escapes; a pipe gets the bytes.
        (
            80,
            r#"["\u007f\u001b"]"#,
            "cat f |> from json |> to csv; cat f |> from json |> to tsv; \
             cat f |> from json |> to csv | cat",
            "value\n\\u{7f}\\u{1b}\nvalue\n\\u{7f}\\u{1b}\nvalue\n\u{7f}\u{1b}\n",
        ),
        // A formatter gives the text and the style, only for the terminal; `table` takes
        // `-i` over the option of `psh.table`; a formatter that fails shows the raw cell, one report.
        (
            80,
            SIZES,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("size", function(v) return string.format("%.1f MiB", v / 1048576) end)'; cat f |> from json"#,
            "╭───┬───┬─────────╮\n\
             │ # │ n │ size    │\n\
             ├───┼───┼─────────┤\n\
             │ 0 │ a │ 1.2 MiB │\n\
             ╰───┴───┴─────────╯\n",
        ),
        (
            80,
            SIZES,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("size", function(v) return "big" end); psh.table.format("size", nil); psh.table{index=false}'; cat f |> from json |> table -i"#,
            "╭───┬───┬─────────╮\n\
             │ # │ n │ size    │\n\
             ├───┼───┼─────────┤\n\
             │ 0 │ a │ 1258291 │\n\
             ╰───┴───┴─────────╯\n",
        ),
        (
            80,
            ONE,
            r#"TERM=xterm NO_COLOR=; lua 'psh.theme{table_border="", table_index="", table_header=""}; psh.table.format("s", function(v) return v .. "!", "table_number" end)'; cat f |> from json"#,
            "╭───┬────┬────╮\n\
             │ # │ s  │ n  │\n\
             ├───┼────┼────┤\n\
             │ 0 │ \x1b[36ma!\x1b[0m │ \x1b[36m12\x1b[0m │\n\
             ╰───┴────┴────╯\n",
        ),
        (
            80,
            SIZES,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("size", function(v) return v end)'; cat f |> from json |> to jsonl; cat f |> from json | cat; cat f |> from json |> table -b ascii | cat"#,
            "{\"n\":\"a\",\"size\":1258291}\n\
             {\"n\":\"a\",\"size\":1258291}\n\
             +---+---+---------+\n\
             | # | n | size    |\n\
             +---+---+---------+\n\
             | 0 | a | 1258291 |\n\
             +---+---+---------+\n",
        ),
        (
            80,
            r#"[{"n":1},{"n":2}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("n", function(v) return v end)'; cat f |> from json"#,
            "psh: line 1: table: format of n: a string and a style name expected\n\
             ╭───┬───╮\n\
             │ # │ n │\n\
             ├───┼───┤\n\
             │ 0 │ 1 │\n\
             │ 1 │ 2 │\n\
             ╰───┴───╯\n",
        ),
        (
            80,
            r#"[{"n":1}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("n", function(v) error("boom", 0) end)'; cat f |> from json"#,
            "psh: line 1: table: format of n: boom\n\
             ╭───┬───╮\n\
             │ # │ n │\n\
             ├───┼───┤\n\
             │ 0 │ 1 │\n\
             ╰───┴───╯\n",
        ),
        (
            80,
            r#"[{"n":1}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("n", function(v) while true do end end)'; cat f |> from json"#,
            "psh: line 1: table: format of n: took over the time limit\n\
             ╭───┬───╮\n\
             │ # │ n │\n\
             ├───┼───┤\n\
             │ 0 │ 1 │\n\
             ╰───┴───╯\n",
        ),
        // An error object whose `__tostring` never ends does not stop the table; `os.exit` in one cell
        // leaves that cell raw and the others formatted; a newline in a markdown cell is `<br>`.
        (
            80,
            r#"[{"n":1}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("n", function(v) error(setmetatable({}, {__tostring = function() while true do end end})) end)'; cat f |> from json"#,
            "psh: line 1: table: format of n: an error\n\
             ╭───┬───╮\n\
             │ # │ n │\n\
             ├───┼───┤\n\
             │ 0 │ 1 │\n\
             ╰───┴───╯\n",
        ),
        (
            80,
            r#"[{"n":1},{"n":2}]"#,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.format("n", function(v) if v == 1 then os.exit(3) end return "x" .. v end)'; cat f |> from json"#,
            "psh: line 1: table: format of n: the shell can not end here\n\
             ╭───┬────╮\n\
             │ # │ n  │\n\
             ├───┼────┤\n\
             │ 0 │  1 │\n\
             │ 1 │ x2 │\n\
             ╰───┴────╯\n",
        ),
        (
            80,
            ONE,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table{border="markdown", index=false}; psh.table.format("s", function(v) return "a\nb" end)'; cat f |> from json"#,
            "| s      | n  |\n\
             |--------|---:|\n\
             | a<br>b | 12 |\n",
        ),
        // A named theme sets options and styles; the keys of the same call come on top.
        (
            80,
            ONE,
            r#"TERM=xterm NO_COLOR=; lua 'psh.table.theme("t", {border="heavy", padding=0, styles={table_border="", table_index="", table_header="", table_number="\27[33m"}}); psh.table{theme="t"}'; cat f |> from json"#,
            "┏━┳━┳━━┓\n┃#┃s┃n ┃\n┣━╋━╋━━┫\n┃0┃a┃\x1b[33m12\x1b[0m┃\n┗━┻━┻━━┛\n",
        ),
        // Defining a theme does not apply it.
        (
            80,
            ONE,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.theme("t", {border="heavy", index=false})'; cat f |> from json"#,
            "╭───┬───┬────╮\n│ # │ s │ n  │\n├───┼───┼────┤\n│ 0 │ a │ 12 │\n╰───┴───┴────╯\n",
        ),
        (
            80,
            ONE,
            r#"TERM=xterm NO_COLOR=1; lua 'psh.table.theme("t", {border="heavy", padding=0}); psh.table{theme="t", border="ascii", index=false}'; cat f |> from json"#,
            "+-+--+\n|s|n |\n+-+--+\n|a|12|\n+-+--+\n",
        ),
        (80, "[]", "cat f |> from json", ""),
        (80, "[1]", "cat f |> from json |> to json", "[\n  1\n]\n"),
        (80, "[1,2]", "cat f |> from json |> to jsonl", "1\n2\n"),
    ] {
        let dir = TempDir::new();
        dir.file("f", file.as_bytes(), 0o644);
        let mut pty = Pty::start(&dir);
        pty.expect("$ ");
        pty.resize(cols);
        // A short line: the editor does not wrap it in a narrow terminal.
        dir.file("s", format!("{script}; echo end").as_bytes(), 0o644);
        pty.send(". ./s\r");
        pty.expect("./s");
        pty.expect("\r\n");
        let want = want.replace('\n', "\r\n");
        assert_eq!(pty.expect("end\r\n"), want, "{script} of {file} in {cols} columns");
        assert_eq!(pty.finish(), 0, "status after {script}");
    }
}

/// A wrong option of `psh.table` is an error at its line, and changes nothing.
#[test]
fn table_option_errors() {
    for (call, want) in [
        ("psh.table { nope = 1 }", "config.lua:1: nope: no such option"),
        ("psh.table { border = 'x' }", "config.lua:1: border: no such border"),
        ("psh.table { index = 1 }", "config.lua:1: index: true or false expected"),
        ("psh.table { header_rule = 'y' }", "config.lua:1: header_rule: true or false expected"),
        ("psh.table { padding = 5 }", "config.lua:1: padding: 0 to 4 expected"),
        ("psh.table { padding = 1.5 }", "config.lua:1: padding: 0 to 4 expected"),
        ("psh.table { theme = 'nope' }", "config.lua:1: theme: no such theme nope"),
        ("psh.table.theme('t', { nope = 1 })", "config.lua:1: nope: no such option"),
        ("psh.table.theme('t', { border = 'x' })", "config.lua:1: border: no such border"),
        (
            "psh.table.theme('t', { styles = { table_x = '' } })",
            "config.lua:1: table_x: no such color",
        ),
        (
            "psh.table.theme('t', { styles = { prompt = '' } })",
            "config.lua:1: prompt: not a table style",
        ),
        (
            "psh.table.theme('t', { styles = { table_border = 'red' } })",
            "config.lua:1: table_border: not a color sequence",
        ),
        (
            "psh.table.theme('default', {})",
            "config.lua:1: psh.table.theme: a name other than default",
        ),
        // The whole call fails: the good key before the bad one does not stay.
        ("psh.table { index = false, padding = 9 }", "config.lua:1: padding: 0 to 4 expected"),
    ] {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.0.join("config/pumice")).expect("folder");
        dir.file("config/pumice/config.lua", call.as_bytes(), 0o644);
        let mut pty = Pty::start(&dir);
        assert!(pty.expect("$ ").contains(want), "{call}");
        pty.send("exit\r");
        assert_eq!(pty.finish(), 0);
    }
}

/// A data command in Lua. The config, a pipeline, and a text that its output holds.
#[test]
fn data_lua_rows() {
    const TOP: &str = "psh.data.command('top', function(rows, args)\n\
        table.sort(rows, function(a, b) return (a.size or 0) > (b.size or 0) end)\n\
        return { table.unpack(rows, 1, tonumber(args[1]) or 5) } end)";
    const SIZES: &str = r#"echo '[{"name":"a","size":1},{"name":"b","size":3},{"name":"c","size":2}]' |> from json"#;
    const WIDE: &str = r#"echo '[{"b":1,"a":2}]' |> from json"#;
    for (config, line, want) in [
        (
            TOP,
            &format!("{SIZES} |> top 2 |> select name size |> to jsonl"),
            "{\"name\":\"b\",\"size\":3}\r\n{\"name\":\"c\",\"size\":2}\r\n",
        ),
        // The columns of the input first, then the new ones by name.
        (
            "psh.data.command('f', function(rows) rows[1].a = 9; rows[1].d = 1; rows[1].c = 2; return rows end)",
            &format!("{WIDE} |> f |> to jsonl"),
            "{\"b\":1,\"a\":9,\"c\":2,\"d\":1}\r\n",
        ),
        (
            "psh.data.command('n', function() end)",
            &format!("{WIDE} |> n |> to json | cat"),
            "[]\r\n",
        ),
        // The first stage has no input.
        (
            "psh.data.command('n', function(rows) return { { n = #rows } } end)",
            &"echo 1 |> n < /dev/null |> to jsonl".to_owned(),
            "{\"n\":0}",
        ),
        (
            "psh.data.command('bad', function() error('boom') end)",
            &format!("{WIDE} |> bad |> to json | cat"),
            "psh: line 1: bad: ",
        ),
        (
            "psh.data.command('bad', function() return print end)",
            &format!("{WIDE} |> bad"),
            "bad: a function can not be JSON",
        ),
        // A pipeline inside the function does not end the stage.
        (
            "psh.data.command('f', function(rows) psh.run(\"echo '[]' |> from json\"); return rows end)",
            &format!("{WIDE} |> f |> to jsonl; echo s$?"),
            "{\"b\":1,\"a\":2}\r\ns0",
        ),
        ("psh.data.command('sql', print)", &"echo".to_owned(), "sql: a built-in data command"),
    ] {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.0.join("config/pumice")).expect("folder");
        dir.file("config/pumice/config.lua", config.as_bytes(), 0o644);
        let mut pty = Pty::start(&dir);
        let mut out = pty.expect("$ ");
        dir.file("s", format!("{line}; echo end").as_bytes(), 0o644);
        pty.send(". ./s\r");
        out += &pty.expect("end\r\n");
        assert!(out.contains(want), "{line} of {config}: {out:?}");
        assert_eq!(pty.finish(), 0);
    }
}

/// A plugin that fails on a built-in name keeps none of its data commands.
#[test]
fn a_failed_plugin_keeps_no_data_command() {
    let dir = TempDir::new();
    std::fs::create_dir_all(dir.0.join("config/pumice")).expect("folder");
    std::fs::create_dir_all(dir.0.join("d/lua/d")).expect("folder");
    dir.file("config/pumice/config.lua", b"psh.plugin('~/d')", 0o644);
    dir.file("d/plugin.lua", b"return { name = 'd' }", 0o644);
    let init = "psh.data.command('kept', print); psh.data.command('sql', print)";
    dir.file("d/lua/d/init.lua", init.as_bytes(), 0o644);
    let mut pty = Pty::start(&dir);
    let out = pty.expect("$ ");
    assert!(out.contains("sql: a built-in data command"), "{out:?}");
    dir.file("s", b"echo '[1]' |> from json |> kept; echo s$?; echo end", 0o644);
    pty.send(". ./s\r");
    let ran = pty.expect("end\r\n");
    assert!(ran.contains("kept: not found") && ran.contains("s127"), "{ran:?}");
    assert_eq!(pty.finish(), 0);
}

/// A plugin defines a theme that `table --themes` lists; one that fails after its call leaves none.
#[test]
fn plugin_themes() {
    for (init, config, want) in [
        ("psh.table.theme('mine', { padding = 0 })", "", "default\r\nmine\r\n"),
        ("psh.table.theme('mine', { padding = 0 }); error('boom')", "", "default\r\n"),
        (
            "psh.table.theme('mine', { padding = 0 })",
            "psh.table { theme = 'mine' }",
            "default\r\nmine\r\n",
        ),
    ] {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.0.join("config/pumice")).expect("folder");
        std::fs::create_dir_all(dir.0.join("d/lua/d")).expect("folder");
        dir.file(
            "config/pumice/config.lua",
            format!("psh.plugin('~/d'); {config}").as_bytes(),
            0o644,
        );
        dir.file("d/plugin.lua", b"return { name = 'd' }", 0o644);
        dir.file("d/lua/d/init.lua", init.as_bytes(), 0o644);
        let mut pty = Pty::start(&dir);
        pty.expect("$ ");
        dir.file("s", b"echo |> table --themes; echo end", 0o644);
        pty.send(". ./s\r");
        pty.expect("./s");
        pty.expect("\r\n");
        assert_eq!(pty.expect("end\r\n"), want, "{init} then {config}");
        assert_eq!(pty.finish(), 0);
    }
}
