use crate::common::{check, show, tokens};

#[test]
fn trees() {
    check(show, &[("", ""), ("echo 'a", "! 1:6 Incomplete unterminated single quote")]);
}

const TOKENS_OF_OPERATORS_BLANKS_AND_COMMENTS: &[(&str, &str)] = &[
    (
        "a\\\nb  # note\n\tc",
        r##"Word:a LineContinuation:"\\\n" Word:b __ Comment:"# note" Newline:"\n" \t Word:c"##,
    ),
    (
        "a<b>c>>d>|e<>f<&1>&2 && g || h ; i & j | k",
        "Word:a Operator:< Word:b Operator:> Word:c Operator:>> Word:d Operator:>| Word:e Operator:<> Word:f Operator:<& Word:1 Operator:>& Word:2 _ Operator:&& _ Word:g _ Operator:|| _ Word:h _ Operator:; _ Word:i _ Operator:& _ Word:j _ Operator:| _ Word:k",
    ),
    (
        "(a); case x in (a|b) c;; d) e;& esac",
        "Operator:( Word:a Operator:) Operator:; _ Reserved:case _ Word:x _ Reserved:in _ Operator:( Word:a Operator:| Word:b Operator:) _ Word:c Operator:;; _ Word:d Operator:) _ Word:e Operator:;& _ Reserved:esac",
    ),
    ("a<<b\nb\n", r#"Word:a Operator:<< Word:b Newline:"\n" HereDocEnd:"b\n""#),
    ("a<<-b\nb\n", r#"Word:a Operator:<<- Word:b Newline:"\n" HereDocEnd:"b\n""#),
    (
        "a<\\\n<\\\n-b\nb\n",
        r#"Word:a Operator:< LineContinuation:"\\\n" Operator:< LineContinuation:"\\\n" Operator:- Word:b Newline:"\n" HereDocEnd:"b\n""#,
    ),
    (
        "if x; then y=1 if; fi",
        "Reserved:if _ Word:x Operator:; _ Reserved:then _ AssignmentName:y= Word:1 _ Word:if Operator:; _ Reserved:fi",
    ),
];

#[test]
fn tokens_of_operators_blanks_and_comments() {
    check(tokens, TOKENS_OF_OPERATORS_BLANKS_AND_COMMENTS);
}
