use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("echo $ab_1-x", "[echo (w $ab_1 -x)]"),
    ("echo $10", "[echo (w $1 0)]"),
    ("echo ${@}", "[echo $@]"),
    ("echo ${$}", "[echo $$]"),
    ("echo ${#name}", "[echo ($# name)]"),
    ("echo ${#_a1}", "[echo ($# _a1)]"),
    ("echo ${##}", "[echo ($# #)]"),
    ("echo ${#$}", "[echo ($# $)]"),
    ("echo ${#?x}", "[echo ($ # ? x)]"),
    ("echo ${#=x}", "[echo ($ # = x)]"),
    ("echo ${#:+x}", "[echo ($ # :+ x)]"),
    ("echo ${#:=x}", "[echo ($ # := x)]"),
    ("echo ${#:?x}", "[echo ($ # :? x)]"),
    ("echo ${#%%x}", "[echo ($ # %% x)]"),
    ("echo ${#+}", "[echo ($ # + (w))]"),
    ("echo ${###}", "[echo ($ # ## (w))]"),
    (r#"echo ${#-""}"#, "[echo ($ # - (dq))]"),
    ("echo ${x=w}", "[echo ($ x = w)]"),
    ("echo ${x:=w}", "[echo ($ x := w)]"),
    ("echo ${x?w}", "[echo ($ x ? w)]"),
    ("echo ${x:?w}", "[echo ($ x :? w)]"),
    ("echo ${x+w}", "[echo ($ x + w)]"),
    ("echo ${x:+w}", "[echo ($ x :+ w)]"),
    ("echo ${x%w}", "[echo ($ x % w)]"),
    ("echo ${x%%w}", "[echo ($ x %% w)]"),
    ("echo ${x%}", "[echo ($ x % (w))]"),
    ("echo ${x##}", "[echo ($ x ## (w))]"),
    (r#"echo "${x-\$}""#, r"[echo (dq ($ x - \$))]"),
    (r#"echo "${x-\`}""#, r"[echo (dq ($ x - \`))]"),
    (r#"echo "${x-\'}""#, r#"[echo (dq ($ x - "\\'"))]"#),
    (r#"echo "${x#\'}""#, r"[echo (dq ($ x # \'))]"),
    (r#"echo "${x#\a}""#, r#"[echo (dq ($ x # "\\a"))]"#),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("echo ${x:%a}", "! 1:10 Unexpected expected `-`, `=`, `?` or `+` after `:`"),
    ("echo ${x:%%a}", "! 1:10 Unexpected expected `-`, `=`, `?` or `+` after `:`"),
    ("echo ${a.b}", "! 1:9 Unexpected expected `}` or a parameter operator, found `.b}`"),
    ("echo ${1x}", "! 1:8 Unexpected expected a parameter name, found `1x}`"),
    ("echo ${", "! 1:8 Incomplete expected a parameter name, found end of input"),
    ("echo ${x:", "! 1:10 Incomplete expected `-`, `=`, `?` or `+` after `:`"),
    ("echo ${x:-", "! 1:11 Incomplete expected `}`, found end of input"),
    ("echo ${x:-${y", "! 1:14 Incomplete expected `}` or a parameter operator, found end of input"),
    ("echo ${x-'a}", "! 1:10 Incomplete unterminated single quote"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_PARAMETERS: &[(&str, &str)] = &[
    ("echo $name $1 $@", "Word:echo _ Parameter:$name _ Parameter:$1 _ Parameter:$@"),
];

#[test]
fn tokens_of_parameters() {
    check(tokens, TOKENS_OF_PARAMETERS);
}

#[test]
fn spans() {
    check_spans(&[("echo ${name}", "param", &["${name}"])]);
}
