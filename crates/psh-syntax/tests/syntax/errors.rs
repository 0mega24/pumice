use psh_syntax::{ErrorKind, SyntaxError, parse};

use crate::common::{assert_lossless, check, show};

/// The depth that the parser permits, in nested commands (`MAX_DEPTH` in the lexer).
const MAX_DEPTH: usize = 200;

/// A name and a function that nests a construct to a given depth.
type Form = (&'static str, fn(usize) -> String);

/// A name, the depth where the construct first fails, and the function that nests it.
type Limit = (&'static str, usize, fn(usize) -> String);

/// The errors of `src`, parsed on a thread with 2 MiB of stack like a default test thread.
fn errors_on_small_stack(src: String) -> Vec<SyntaxError> {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(move || parse(&src).errors)
        .expect("thread must start")
        .join()
        .expect("parsing must not overflow the stack")
}

const POSITIONS_AND_MESSAGES: &[(&str, &str)] = &[
    ("fi", "! 1:1 Unexpected expected a command, found `fi`"),
    ("a\nb\n  fi", "[a] [b] ! 3:3 Unexpected expected a command, found `fi`"),
    ("a\n\n\u{e9};fi", "[a] ! 3:3 Unexpected expected a command, found `fi`"),
    ("\u{1f600}\u{1f600} )", "! 1:4 Unexpected expected a newline or `;`, found `)`"),
    ("if \u{e9}", "! 1:5 Incomplete expected `then`, found end of input"),
    ("if a\n\n", "! 3:1 Incomplete expected `then`, found end of input"),
    ("echo \u{e9} 'abc", "! 1:8 Incomplete unterminated single quote"),
    ("cat >", "! 1:6 Incomplete expected a file name, found end of input"),
    ("cat >\n", "! 1:6 Unexpected expected a file name, found newline"),
    ("( a ) b", "! 1:7 Unexpected expected a newline or `;`, found `b`"),
    ("cat > &&", "! 1:7 Unexpected expected a file name, found `&&`"),
    ("cat > ||", "! 1:7 Unexpected expected a file name, found `||`"),
    ("cat > ;;", "! 1:7 Unexpected expected a file name, found `;;`"),
    ("cat > ;&", "! 1:7 Unexpected expected a file name, found `;&`"),
    ("cat > <<-", "! 1:7 Unexpected expected a file name, found `<<-`"),
    ("cat > <<", "! 1:7 Unexpected expected a file name, found `<<`"),
    ("cat > >>", "! 1:7 Unexpected expected a file name, found `>>`"),
    ("cat > <&", "! 1:7 Unexpected expected a file name, found `<&`"),
    ("cat > >&", "! 1:7 Unexpected expected a file name, found `>&`"),
    ("cat > <>", "! 1:7 Unexpected expected a file name, found `<>`"),
    ("cat > >|", "! 1:7 Unexpected expected a file name, found `>|`"),
    ("cat > |", "! 1:7 Unexpected expected a file name, found `|`"),
    ("cat > &", "! 1:7 Unexpected expected a file name, found `&`"),
    ("cat > ;", "! 1:7 Unexpected expected a file name, found `;`"),
    ("cat > <", "! 1:7 Unexpected expected a file name, found `<`"),
    ("cat > >", "! 1:7 Unexpected expected a file name, found `>`"),
    ("cat > (", "! 1:7 Unexpected expected a file name, found `(`"),
    ("cat > )", "! 1:7 Unexpected expected a file name, found `)`"),
    (
        "f() abcdefghijklmnopqrstuvwxyz",
        "! 1:5 Unexpected expected a compound command, found `abcdefghijklmnopqrst`",
    ),
    (
        "f() abcdefghijklmnopqrs",
        "! 1:5 Unexpected expected a compound command, found `abcdefghijklmnopqrs`",
    ),
    ("f() ab;cd", "! 1:5 Unexpected expected a compound command, found `ab`"),
];

#[test]
fn positions_and_messages() {
    check(show, POSITIONS_AND_MESSAGES);
}

const INCOMPLETE_AND_UNEXPECTED: &[(&str, &str)] = &[
    ("if a", "! 1:5 Incomplete expected `then`, found end of input"),
    ("while a", "! 1:8 Incomplete expected `do`, found end of input"),
    ("until a", "! 1:8 Incomplete expected `do`, found end of input"),
    ("for x", "! 1:6 Incomplete expected `do`, found end of input"),
    ("case x", "! 1:7 Incomplete expected `in`, found end of input"),
    ("{ a", "! 1:4 Incomplete expected `}`, found end of input"),
    ("( a", "! 1:4 Incomplete expected `)`, found end of input"),
    ("a &&", "! 1:5 Incomplete expected a command, found end of input"),
    ("a ||", "! 1:5 Incomplete expected a command, found end of input"),
    ("a |", "! 1:4 Incomplete expected a command, found end of input"),
    ("cat <<", "! 1:7 Incomplete expected a here-document delimiter, found end of input"),
    ("f()", "! 1:4 Incomplete expected a compound command, found end of input"),
    ("echo 'a", "! 1:6 Incomplete unterminated single quote"),
    ("echo \"a", "! 1:6 Incomplete unterminated double quote"),
    ("echo $(a", "! 1:9 Incomplete expected `)`, found end of input"),
    ("echo `a", "! 1:6 Incomplete unterminated backquote"),
    ("echo ${a", "! 1:9 Incomplete expected `}` or a parameter operator, found end of input"),
    ("!", "! 1:2 Incomplete expected a command, found end of input"),
    ("if a; then\n  b\n", "! 3:1 Incomplete expected `fi`, found end of input"),
    ("done", "! 1:1 Unexpected expected a command, found `done`"),
    ("esac", "! 1:1 Unexpected expected a command, found `esac`"),
    ("}", "! 1:1 Unexpected expected a command, found `}`"),
    (")", "! 1:1 Unexpected expected a command, found `)`"),
    (";;", "! 1:1 Unexpected expected a command, found `;;`"),
    ("&&", "! 1:1 Unexpected expected a command, found `&&`"),
    ("|", "! 1:1 Unexpected expected a command, found `|`"),
    (";", "! 1:1 Unexpected expected a command, found `;`"),
    ("if a; fi", "! 1:7 Unexpected expected `then`, found `fi`"),
    ("a ) b", "! 1:3 Unexpected expected a newline or `;`, found `)`"),
    ("{ a; ) }", "! 1:6 Unexpected expected `}`, found `)`"),
];

#[test]
fn incomplete_and_unexpected() {
    check(show, INCOMPLETE_AND_UNEXPECTED);
}

const RECOVERY_KEEPS_THE_COMMANDS_BEFORE_AND_AFTER_AN_ERROR: &[(&str, &str)] = &[
    ("echo a\nfi\necho b\n", "[echo a] [echo b] ! 2:1 Unexpected expected a command, found `fi`"),
    ("a; fi; b\nc\n", "[c] ! 1:4 Unexpected expected a command, found `fi`"),
    (
        "fi\ndone\n)\necho ok\n",
        "[echo ok] ! 1:1 Unexpected expected a command, found `fi` ! 2:1 Unexpected expected a command, found `done` ! 3:1 Unexpected expected a command, found `)`",
    ),
    (
        "fi 'a\nb' && ( ; | > x\necho ok\n",
        "[echo ok] ! 1:1 Unexpected expected a command, found `fi`",
    ),
    ("fi 'unterminated", "! 1:1 Unexpected expected a command, found `fi`"),
    ("fi $(a\necho ok\n", "! 1:1 Unexpected expected a command, found `fi`"),
    ("a\nfi", "[a] ! 2:1 Unexpected expected a command, found `fi`"),
    ("fi # c\n\n# d\necho ok\n", "[echo ok] ! 1:1 Unexpected expected a command, found `fi`"),
    ("if a; then b; fi\nwhile c; do d; done\n", "(if [a] [b]) (while [c] [d])"),
];

#[test]
fn recovery_keeps_the_commands_before_and_after_an_error() {
    check(show, RECOVERY_KEEPS_THE_COMMANDS_BEFORE_AND_AFTER_AN_ERROR);
}

#[test]
fn nesting_past_the_limit_is_too_deep_for_each_recursive_form() {
    let forms: [Form; 11] = [
        ("subshell", |n| "(".repeat(n) + "a" + &")".repeat(n)),
        ("brace group", |n| "{ ".repeat(n) + "a;" + &" }".repeat(n)),
        ("if", |n| "if ".repeat(n) + "a" + &"; then a; fi".repeat(n)),
        ("while", |n| "while ".repeat(n) + "a" + &"; do a; done".repeat(n)),
        ("for", |n| "for x in a; do ".repeat(n) + "a;" + &" done".repeat(n)),
        ("case", |n| "case x in a) ".repeat(n) + "a" + &";; esac".repeat(n)),
        ("command substitution", |n| format!("echo {}a{}", "$(".repeat(n), ")".repeat(n))),
        ("quoted command substitution", |n| {
            format!("echo {}a{}", "\"$(".repeat(n), ")\"".repeat(n))
        }),
        ("parameter word", |n| format!("echo {}a{}", "${a:-".repeat(n), "}".repeat(n))),
        ("quoted parameter word", |n| format!("echo {}a{}", "\"${a:-".repeat(n), "}\"".repeat(n))),
        ("function body", |n| "f() ( ".repeat(n) + "a" + &" )".repeat(n)),
    ];
    for (name, make) in forms {
        let errors = errors_on_small_stack(make(MAX_DEPTH + 100));
        assert!(
            errors.iter().any(|e| e.kind == ErrorKind::TooDeep),
            "{name} nested {} deep must give TooDeep, got {errors:?}",
            MAX_DEPTH + 100,
        );
    }
}

#[test]
fn nesting_at_the_limit_is_accepted_and_one_more_level_is_not() {
    let forms: [Limit; 6] = [
        ("subshell", MAX_DEPTH, |n| "(".repeat(n) + "a" + &")".repeat(n)),
        ("brace group", MAX_DEPTH, |n| "{ ".repeat(n) + "a;" + &" }".repeat(n)),
        ("if", MAX_DEPTH, |n| "if ".repeat(n) + "a" + &"; then a; fi".repeat(n)),
        ("command substitution", MAX_DEPTH / 2, |n| {
            format!("echo {}a{}", "$(".repeat(n), ")".repeat(n))
        }),
        ("parameter word", MAX_DEPTH, |n| format!("echo {}a{}", "${a:-".repeat(n), "}".repeat(n))),
        ("function body", MAX_DEPTH / 2, |n| "f() ( ".repeat(n) + "a" + &" )".repeat(n)),
    ];
    for (name, first_too_deep, make) in forms {
        let fits = errors_on_small_stack(make(first_too_deep - 1));
        assert!(
            fits.is_empty(),
            "{name} at {} levels must parse, got {fits:?}",
            first_too_deep - 1
        );
        let over = errors_on_small_stack(make(first_too_deep));
        assert_eq!(
            over.first().map(|e| e.kind),
            Some(ErrorKind::TooDeep),
            "{name} at {first_too_deep} levels",
        );
    }
}

#[test]
fn too_deep_error_points_at_the_construct_that_is_too_deep() {
    let src = "(".repeat(MAX_DEPTH) + "a" + &")".repeat(MAX_DEPTH);
    let errors = errors_on_small_stack(src);
    assert_eq!(errors.len(), 1, "one error");
    assert_eq!(errors[0].message, "nesting too deep", "message");
    assert_eq!(errors[0].offset, MAX_DEPTH, "offset of the innermost command");
}

#[test]
fn too_deep_input_is_skipped_and_the_next_line_parses() {
    let src = "(".repeat(300) + "a" + &")".repeat(300) + "\necho ok\n";
    let parse = parse(&src);
    assert_lossless(&src, &parse.tokens);
    assert_eq!(parse.errors.len(), 1, "one TooDeep error, got {:?}", parse.errors);
    assert_eq!(parse.errors[0].kind, ErrorKind::TooDeep, "kind");
    assert_eq!(parse.program.commands.len(), 1, "the next line is a command");
}

#[test]
fn backquote_inside_backquote_counts_toward_the_limit() {
    let src = format!("echo `{}a{}`", "$(".repeat(MAX_DEPTH), ")".repeat(MAX_DEPTH));
    let errors = errors_on_small_stack(src);
    assert!(errors.iter().any(|e| e.kind == ErrorKind::TooDeep), "got {errors:?}");
}

#[test]
fn recovery_after_errors_in_nested_constructs_resets_the_depth() {
    let src = "( ( )\n".repeat(MAX_DEPTH) + "echo ok\n";
    let parse = parse(&src);
    assert_eq!(parse.errors.len(), MAX_DEPTH, "one error per bad line, none TooDeep");
    assert!(parse.errors.iter().all(|e| e.kind == ErrorKind::Unexpected), "all Unexpected");
    assert_eq!(parse.program.commands.len(), 1, "the last line parses");
    assert_lossless(&src, &parse.tokens);
}

#[test]
fn backquote_nesting_counts_toward_the_depth_limit() {
    let src = format!("echo {}`echo $(a)`{}", "$(echo ".repeat(98), ")".repeat(98));
    assert_eq!(parse(&src).errors.first().map(|e| e.kind), Some(ErrorKind::TooDeep), "depth");
}
