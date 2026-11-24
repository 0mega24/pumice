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
    ("echo $a[1] ${a[1]}", r#"[echo (w $a "[1]") $a[1]]"#),
    ("echo ${a[@]} ${a[*]} ${a[@]%x}", "[echo $a@ $a* ($ a@ % x)]"),
    (
        "echo ${(j:,:)a} ${(s[x y])a} ${(f)a} ${(F)a} ${(U)a:-w} ${(kv@)a[@]}",
        r#"[echo $[Join(",")]a $[Split("x y")]a $[Split("\n")]a $[Join("\n")]a ($ [Upper]a :- w) $[Keys, Values, Each]a@]"#,
    ),
    ("echo ${(qQL)a}", "[echo $[Quote, Unquote, Lower]a]"),
    ("echo ${!a[@]} ${!a[*]} ${#a[@]}", "[echo ($! a@) ($! a*) ($# a@)]"),
    (r#"echo "${a["]"b[0] ]:-x}""#, r#"[echo (dq ($ a[(w (dq "]") "b[0] ")] :- x))]"#),
    ("echo ${a['@']} ${a[@x]}", r#"[echo $a[(sq "@")] $a[@x]]"#),
    ("echo ${!-x}", "[echo ($ ! - x)]"),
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
    ("echo ${a[1", "! 1:11 Incomplete expected a subscript and `]`, found end of input"),
    ("echo ${a[]}", "! 1:10 Unexpected expected a subscript and `]`, found `]}`"),
    ("echo ${1[0]}", "! 1:9 Unexpected expected `}` or a parameter operator, found `[0]}`"),
    ("echo ${!a}", "! 1:9 Unexpected expected `}` or a parameter operator, found `a}`"),
    ("echo ${!a[1]}", "! 1:9 Unexpected expected `}` or a parameter operator, found `a[1]}`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_PARAMETERS: &[(&str, &str)] =
    &[("echo $name $1 $@", "Word:echo _ Parameter:$name _ Parameter:$1 _ Parameter:$@")];

#[test]
fn tokens_of_parameters() {
    check(tokens, TOKENS_OF_PARAMETERS);
}

#[test]
fn spans() {
    check_spans(&[("echo ${name}", "param", &["${name}"])]);
}
