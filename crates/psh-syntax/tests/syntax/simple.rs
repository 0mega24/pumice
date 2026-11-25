use crate::common::{check, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("_=x", "[(= _ x)]"),
    ("a+=x b+c=d", r"[(+= a x) b+c=d]"),
    ("a=(x 'y z')", r#"[(= a (array x (sq "y z")))]"#),
    ("a+=( # c\n x\n)  cmd", "[(+= a (array x)) cmd]"),
    ("a=([k]=v [1]+= w [x] [y]z)", r#"[(= a (array (= [k] v) (+= [1] (w)) w "[x]" "[y]z"))]"#),
    ("a[1]=x b[ $i+1 ]+=y", r#"[(= a[1] x) (+= b[(w " " $i "+1 ")] y)]"#),
    (r#"a['b]'c[0]"]"\]]=x"#, r#"[(= a[(w (sq "b]") "c[0]" (dq "]") \])] x)]"#),
    ("a[$(echo ])]=x", r#"[(= a[(cs [echo "]"])] x)]"#),
    ("a[$(echo ')' \")\"; (b)\n)]=x", r#"[(= a[(cs (; [echo (sq ")") (dq ")")] (sub [b])))] x)]"#),
    (r#"a["it's (["]=x"#, r#"[(= a[(dq "it's ([")] x)]"#),
    (r#"a["$(echo "]=")"]x"#, r#"[(w "a[" (dq (cs [echo (dq "]=")])) "]x")]"#),
    ("a[`echo ]`]=x b[${b-]}]=x", r#"[(= a[(bq "echo ]" [echo "]"])] x) (= b[($ b - "]")] x)]"#),
    (r#"a["${b-"]"}"]=x b[$((1))]=x"#, r#"[(= a[(dq ($ b - (dq "]")))] x) (= b[(ar "1")] x)]"#),
    ("a[1] a[b =c a[1]x=c", r#"["a[1]" "a[b" =c "a[1]x=c"]"#),
    ("a[]=x\na[\n]=x", r#"["a[]=x"] ["a["] ["]=x"]"#),
    ("a\\\n[1\\\n]\\\n+=x b\\\n+=\\\n(x)", "[(+= a[1] x) (+= b (array x))]"),
    (
        "declare -A m=([k]=v) a+=w c[1]=d e",
        "[declare -A (= m (array (= [k] v))) (+= a w) (= c[1] d) e]",
    ),
    ("export a=b\nlocal a=b", "[export (= a b)] [local (= a b)]"),
    ("readonly a=b\ntypeset a=b", "[readonly (= a b)] [typeset (= a b)]"),
    (r"a['\']=x", r#"[(= a[(sq "\\")] x)]"#),
    (r#"echo *""(.) *(!)"#, r#"[echo (w * (dq) "(.)") "*(!)"]"#),
    (
        "echo @(a |b;c&<(d)>\n)e *() *(. ) f*x(.)",
        r#"[echo "@(a |b;c&<(d)>\n)e" "*()" "*(. )" "f*x(.)"]"#,
    ),
    (r#"x=!("a)"$b\)) +(c)*(?(d))"#, r#"[(= x (w "!(" (dq "a)") $b \) ")")) "+(c)*(?(d))"]"#),
    ("!(a) && b !(c)", r#"(&& (! (sub [a])) [b "!(c)"])"#),
    ("echo a=b export c=d", "[echo a=b export c=d]"),
    ("let a=1 b+=2 c=(1) d+=(2) e=3", "[let a=1 b+=2 (= c (array 1)) (+= d (array 2)) e=3]"),
    ("'local' a=b", r#"[(sq "local") a=b]"#),
    (
        "echo *(.) a?(/) [a]*(N) x*(.om[1,3]) *(^.)",
        r#"[echo "*(.)" "a?(/)" "[a]*(N)" "x*(.om[1,3])" "*(^.)"]"#,
    ),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("}", "! 1:1 Unexpected expected a command, found `}`"),
    ("echo )", "! 1:6 Unexpected expected a newline or `;`, found `)`"),
    ("a=(x", "! 1:5 Incomplete expected `)`, found end of input"),
    ("a=(\n", "! 2:1 Incomplete expected `)`, found end of input"),
    ("a=(x;)", "! 1:5 Unexpected expected `)`, found `;`"),
    ("a=([k]='", "! 1:8 Incomplete unterminated single quote"),
    ("echo a=(x)", "! 1:8 Unexpected expected a newline or `;`, found `(`"),
    ("echo a(.)", "! 1:7 Unexpected expected a newline or `;`, found `(`"),
    ("echo \\@(a)", "! 1:8 Unexpected expected a newline or `;`, found `(`"),
    ("echo *x()", "! 1:8 Unexpected expected a newline or `;`, found `(`"),
    ("echo @(a|')' (b)\n", "! 1:7 Incomplete unterminated extended pattern"),
    ("echo `a @(b`", "! 1:10 Unexpected unterminated extended pattern"),
    ("echo *(.", "! 1:7 Incomplete unterminated glob qualifier"),
    ("echo *(", "! 1:7 Incomplete unterminated glob qualifier"),
    (r#"echo "*"(.)"#, "! 1:9 Unexpected expected a newline or `;`, found `(`"),
    ("a[$(echo ]", "! 1:11 Incomplete expected `)`, found end of input"),
    (
        "a[$(case x in x) ]=;; esac)",
        "! 1:28 Incomplete expected a subscript and `]`, found end of input",
    ),
    ("a[$(case x in x) ]=;; esac)]x", "! 1:28 Unexpected expected `]=`, found `]x`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_NAMES_AND_RESERVED_WORDS: &[(&str, &str)] = &[
    ("a_1=x", "AssignmentName:a_1= Word:x"),
    ("function f", "Reserved:function _ Word:f"),
    ("<(a) <<<b", "CommandSubstitution:<( Word:a CommandSubstitution:) _ Operator:<<< Word:b"),
    (
        "a[1]+=x b=([k]=x)",
        "AssignmentName:a[ Word:1 AssignmentName:]+= Word:x _ AssignmentName:b= AssignmentName:( AssignmentName:[ Word:k AssignmentName:]= Word:x AssignmentName:)",
    ),
    (
        "[[ a == b || c<d ]];((1))",
        "Reserved:[[ _ Word:a _ Word:== _ Word:b _ Operator:|| _ Word:c Operator:< Word:d _ Reserved:]] Operator:; Arithmetic:((1))",
    ),
];

#[test]
fn tokens_of_names_and_reserved_words() {
    check(tokens, TOKENS_OF_NAMES_AND_RESERVED_WORDS);
}
