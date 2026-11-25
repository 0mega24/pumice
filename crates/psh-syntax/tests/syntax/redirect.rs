use crate::common::{check, check_spans, show};

const TREES: &[(&str, &str)] = &[
    ("echo 12 2<(a) 3>x", "[echo 12 (w 2 (ps< [a])) (3> x)]"),
    ("cmd >> target", "[cmd (>> target)]"),
    ("cmd >| target", "[cmd (>| target)]"),
    ("cmd <> target", "[cmd (<> target)]"),
    ("cmd <& target", "[cmd (<& target)]"),
    ("cmd 0<x", "[cmd (0< x)]"),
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

const SPANS: &[(&str, &str, &[&str])] = &[("cmd <& target", "redir", &["<& target"])];

#[test]
fn spans() {
    check_spans(SPANS);
}
