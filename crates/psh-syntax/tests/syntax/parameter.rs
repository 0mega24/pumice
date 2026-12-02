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
    ("echo ${.sh.file%/*}", "[echo ($ .sh.file % /*)]"),
    ("echo ${(%):-%x}", "[echo ($ [Unknown('%')] :- %x)]"),
    ("echo ${!a[@]} ${!a[*]} ${#a[@]}", "[echo ($! a@) ($! a*) ($# a@)]"),
    (r#"echo "${a["]"b[0] ]:-x}""#, r#"[echo (dq ($ a[(w (dq "]") "b[0] ")] :- x))]"#),
    ("echo ${a['@']} ${a[@x]}", r#"[echo $a[(sq "@")] $a[@x]]"#),
    ("echo ${!-x} ${!#x} ${!#}", "[echo ($ ! - x) ($ ! # x) ($ ! # (w))]"),
    ("echo ${!a} ${!1} ${!a[1]} ${!a:-x}", "[echo $!a $!1 $!a[1] ($ !a :- x)]"),
    ("echo ${!a[@]-x} ${!a[*]//x}", "[echo ($ !a@ - x) ($// !a* x (w))]"),
    ("echo ${a/x/y} ${a//x}", "[echo ($/ a x y) ($// a x (w))]"),
    ("echo ${a/#x/} ${a/%x/y}", "[echo ($/# a x (w)) ($/% a x y)]"),
    ("echo ${a////b} ${a///} ${a//}", "[echo ($// a / b) ($// a / (w)) ($// a (w) (w))]"),
    ("echo ${a/} ${a/#/b}", "[echo ($/ a (w) (w)) ($/# a (w) b)]"),
    (r#"echo "${a/'/'\}/"x"\n}""#, r#"[echo (dq ($/ a (w (sq "/") \}) (w (dq x) \n)))]"#),
    ("echo ${a[1]/x/$b/c} ${a/$(b /)/x}", "[echo ($/ a[1] x (w $b /c)) ($/ a (cs [b /]) x)]"),
    ("echo ${a:1} ${a:b:2} ${a::}", "[echo ($: a 1) ($: a b 2) ($: a (w) (w))]"),
    ("echo ${a:0:} ${@:1:2} ${a:%x}", "[echo ($: a 0 (w)) ($: @ 1 2) ($: a %x)]"),
    (r#"echo "${a: -1}" ${a:b?1:2:3}"#, r#"[echo (dq ($: a " -1")) ($: a b?1:2 3)]"#),
    ("echo ${a:(b?1:2)} ${a:(1):)}", r#"[echo ($: a "(b?1:2)") ($: a "(1)" ")")]"#),
    ("echo ${a[b]:c[0]:1} ${a:b?c:1?2:3:4}", r#"[echo ($: a[b] "c[0]" 1) ($: a b?c:1?2:3 4)]"#),
    ("echo ${+a} ${+a[1]}", "[echo ($+ a) ($+ a[1])]"),
    ("echo ${a@Q} ${@@E}", "[echo ($ a @Q) ($ @ @E)]"),
    ("echo ${a^} ${a^^[x]}", r#"[echo ($ a ^ (w)) ($ a ^^ "[x]")]"#),
    ("echo ${a,x} ${a,,}", "[echo ($ a , x) ($ a ,, (w))]"),
    (r#"echo "${a^'x'}""#, r#"[echo (dq ($ a ^ (sq "x")))]"#),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("echo ${.}", "! 1:8 Unexpected expected a parameter name, found `.}`"),
    ("echo ${...}", "! 1:8 Unexpected expected a parameter name, found `...}`"),
    ("echo ${.a.}", "! 1:8 Unexpected expected a parameter name, found `.a.}`"),
    ("echo ${.a..b}", "! 1:8 Unexpected expected a parameter name, found `.a..b}`"),
    ("echo ${x:}", "! 1:10 Unexpected expected an offset, `-`, `=`, `?` or `+` after `:`"),
    ("echo ${x:1", "! 1:11 Incomplete expected `}`, found end of input"),
    ("echo ${x:1:2:3}", "! 1:13 Unexpected expected `}`, found `:3}`"),
    ("echo ${x/a", "! 1:11 Incomplete expected `}`, found end of input"),
    ("echo ${!a", "! 1:10 Incomplete expected `}` or a parameter operator, found end of input"),
    ("echo ${#a/x}", "! 1:10 Unexpected expected `}`, found `/x}`"),
    ("echo ${a.b}", "! 1:9 Unexpected expected `}` or a parameter operator, found `.b}`"),
    ("echo ${1x}", "! 1:8 Unexpected expected a parameter name, found `1x}`"),
    ("echo ${", "! 1:8 Incomplete expected a parameter name, found end of input"),
    ("echo ${x:", "! 1:10 Incomplete expected an offset, `-`, `=`, `?` or `+` after `:`"),
    ("echo ${x:-", "! 1:11 Incomplete expected `}`, found end of input"),
    ("echo ${x:-${y", "! 1:14 Incomplete expected `}` or a parameter operator, found end of input"),
    ("echo ${x-'a}", "! 1:10 Incomplete unterminated single quote"),
    ("echo ${a[1", "! 1:11 Incomplete expected a subscript and `]`, found end of input"),
    ("echo ${a[]}", "! 1:10 Unexpected expected a subscript and `]`, found `]}`"),
    ("echo ${1[0]}", "! 1:9 Unexpected expected `}` or a parameter operator, found `[0]}`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

#[test]
fn ksh_names_are_off_in_posix_mode() {
    for (posix, errors) in [(false, 0), (true, 1)] {
        let next = psh_syntax::parse_next("echo ${.a.b}", 0, posix, &|_, _, _| false);
        assert_eq!(next.errors.len(), errors, "posix={posix}");
    }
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
