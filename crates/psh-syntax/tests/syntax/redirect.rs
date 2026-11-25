use crate::common::{check, check_spans, show};

const TREES: &[(&str, &str)] = &[
    ("echo 12 2<(a) 3>x", "[echo 12 (w 2 (ps< [a])) (3> x)]"),
    ("cmd >> target", "[cmd (>> target)]"),
    ("cmd >| target", "[cmd (>| target)]"),
    ("cmd <> target", "[cmd (<> target)]"),
    ("cmd <& target", "[cmd (<& target)]"),
    ("cmd 0<x", "[cmd (0< x)]"),
    ("cmd &>f &>>g", "[cmd (&> f) (&>> g)]"),
    ("cmd 2&>f", "[cmd 2 (&> f)]"),
    ("cmd <<<w 3<<<\"$x y\" >z", "[cmd (<<< w) (3<<< (dq $x \" y\")) (> z)]"),
    ("cat <<< $(cat <<E\nx\nE\n)", "[cat (<<< (cs [cat (<< E \"x\\n\")]))]"),
    ("cat <(cat <<E\ny\nE\n)", "[cat (ps< [cat (<< E \"y\\n\")])]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("cmd 99999999999>x", "! 1:5 Unexpected file descriptor number too large"),
    ("cat >>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat >|", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <<", "! 1:7 Incomplete expected a here-document delimiter, found end of input"),
    ("cat <<<", "! 1:8 Incomplete expected a here-string, found end of input"),
    ("cat &>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat >\n", "! 1:6 Unexpected expected a file name, found newline"),
    ("cat < )", "! 1:7 Unexpected expected a file name, found `)`"),
    ("cat <<\n", "! 1:7 Unexpected expected a here-document delimiter, found newline"),
    ("cat << ;", "! 1:8 Unexpected expected a here-document delimiter, found `;`"),
    ("( a ) b", "! 1:7 Unexpected expected a newline or `;`, found `b`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

#[test]
fn posix_reads_ampersand_great_as_background_and_output() {
    for (posix, items) in [(false, 1), (true, 2)] {
        let next = psh_syntax::parse_next("cmd &>f", 0, posix, &|_, _, _| false);
        assert_eq!(next.command.map(|list| list.items.len()), Some(items), "posix={posix}");
    }
}

const SPANS: &[(&str, &str, &[&str])] = &[("cmd <& target", "redir", &["<& target"])];

#[test]
fn spans() {
    check_spans(SPANS);
}
