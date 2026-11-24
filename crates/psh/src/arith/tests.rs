use super::eval;
use crate::shell::Shell;

const OVERFLOW: &str = "arithmetic overflow";

#[test]
#[expect(clippy::too_many_lines, reason = "one table of rows")]
fn table() {
    let max = i64::MAX.to_string();
    let min = format!("({} - 1)", i64::MIN + 1);
    let rows: Vec<(String, Result<i64, &str>)> = vec![
        (String::new(), Ok(0)),
        ("  \n".into(), Ok(0)),
        ("1 + 2 * 3".into(), Ok(7)),
        ("(1 + 2) * 3".into(), Ok(9)),
        ("10 - 3 - 2".into(), Ok(5)),
        ("7 / 2".into(), Ok(3)),
        ("-7 / 2".into(), Ok(-3)),
        ("-7 % 3".into(), Ok(-1)),
        ("1 << 4".into(), Ok(16)),
        ("-16 >> 2".into(), Ok(-4)),
        ("1 + 1 << 2".into(), Ok(8)),
        ("1 < 2".into(), Ok(1)),
        ("2 < 2".into(), Ok(0)),
        ("2 > 2".into(), Ok(0)),
        ("1 && 0".into(), Ok(0)),
        ("0 || 1 / 0".into(), Err("division by zero")),
        ("1 && 1 / 0".into(), Err("division by zero")),
        ("0 && (0 || 1 / 0)".into(), Ok(0)),
        ("0 && (1 ? 1 / 0 : 0)".into(), Ok(0)),
        ("0 && bad".into(), Ok(0)),
        ("1 || bad".into(), Ok(1)),
        ("0 ? bad : 2".into(), Ok(2)),
        ("plus + 1".into(), Ok(8)),
        ("2 <= 1".into(), Ok(0)),
        ("2 > 1".into(), Ok(1)),
        ("2 >= 3".into(), Ok(0)),
        ("2 == 2".into(), Ok(1)),
        ("2 != 2".into(), Ok(0)),
        ("6 & 3".into(), Ok(2)),
        ("6 ^ 3".into(), Ok(5)),
        ("6 | 3".into(), Ok(7)),
        ("1 | 2 ^ 3 & 4".into(), Ok(3)),
        ("1 && 2".into(), Ok(1)),
        ("0 || 0".into(), Ok(0)),
        ("0 || 5".into(), Ok(1)),
        ("-5".into(), Ok(-5)),
        ("+5".into(), Ok(5)),
        ("~0".into(), Ok(-1)),
        ("!0".into(), Ok(1)),
        ("!7".into(), Ok(0)),
        ("- - 3".into(), Ok(3)),
        ("1 ? 2 : 3".into(), Ok(2)),
        ("0 ? 2 : 3".into(), Ok(3)),
        ("1 ? 2 : 0 ? 3 : 4".into(), Ok(2)),
        ("0 ? 2 : 0 ? 3 : 4".into(), Ok(4)),
        ("010".into(), Ok(8)),
        ("0x1F".into(), Ok(31)),
        ("0X1f".into(), Ok(31)),
        ("0".into(), Ok(0)),
        ("08".into(), Err("invalid number")),
        ("0xg".into(), Err("invalid number")),
        ("1a".into(), Err("invalid number")),
        ("9223372036854775808".into(), Err("invalid number")),
        (max.clone(), Ok(i64::MAX)),
        ("u + 1".into(), Ok(1)),
        ("e + 1".into(), Ok(1)),
        ("n * 2".into(), Ok(14)),
        ("pad + 1".into(), Ok(8)),
        ("neg".into(), Ok(-4)),
        ("hex".into(), Ok(255)),
        ("bad + 1".into(), Ok(1)),
        ("expr * 2".into(), Ok(6)),
        ("n = 3".into(), Ok(3)),
        ("a = b = 4".into(), Ok(4)),
        ("n += 3".into(), Ok(10)),
        ("n -= 3".into(), Ok(4)),
        ("n *= 3".into(), Ok(21)),
        ("n /= 2".into(), Ok(3)),
        ("n %= 4".into(), Ok(3)),
        ("n <<= 2".into(), Ok(28)),
        ("n >>= 1".into(), Ok(3)),
        ("n &= 3".into(), Ok(3)),
        ("n ^= 1".into(), Ok(6)),
        ("n |= 8".into(), Ok(15)),
        ("n == 7".into(), Ok(1)),
        ("n = 1 ? 2 : 3".into(), Ok(2)),
        ("ro = 1".into(), Err("read-only variable")),
        ("1 = 2".into(), Err("syntax error")),
        ("(n) = 2".into(), Err("syntax error")),
        ("0 && (x = 5)".into(), Ok(0)),
        ("1 || (x = 5)".into(), Ok(1)),
        ("1 ? 2 : (x = 5)".into(), Ok(2)),
        ("0 ? (x = 5) : 2".into(), Ok(2)),
        ("0 && 1/0".into(), Ok(0)),
        ("1 || 1/0".into(), Ok(1)),
        ("1 ? 2 : 1/0".into(), Ok(2)),
        ("0 && (".into(), Err("syntax error: operand expected")),
        ("0 && 1 +".into(), Err("syntax error: operand expected")),
        ("1 +".into(), Err("syntax error: operand expected")),
        ("1 2".into(), Err("syntax error")),
        ("(1".into(), Err("syntax error: missing \")\"")),
        ("1 ? 2".into(), Err("syntax error: missing \":\"")),
        ("n++ + n".into(), Ok(15)),
        ("1,n=2,n+1".into(), Ok(3)),
        (format!("{max} + 1"), Err(OVERFLOW)),
        (format!("{min} - 1"), Err(OVERFLOW)),
        (format!("{max} * 2"), Err(OVERFLOW)),
        (format!("-{min}"), Err(OVERFLOW)),
        (format!("{min} / -1"), Err(OVERFLOW)),
        (format!("{min} % -1"), Err(OVERFLOW)),
        ("1 / 0".into(), Err("division by zero")),
        ("1 % 0".into(), Err("division by zero")),
        ("n /= 0".into(), Err("division by zero")),
        ("1 << 64".into(), Err("shift count out of range")),
        ("1 >> 64".into(), Err("shift count out of range")),
        ("1 << -1".into(), Err("shift count out of range")),
        ("1 << 63".into(), Ok(i64::MIN)),
        ("++n + n".into(), Ok(16)),
        ("--n".into(), Ok(6)),
        ("n-- - n".into(), Ok(1)),
        ("- --n".into(), Ok(-6)),
        ("--3".into(), Ok(3)),
        ("n--1".into(), Ok(8)),
        ("n++(1)".into(), Ok(8)),
        ("n--~0".into(), Ok(6)),
        ("++n++".into(), Err("syntax error")),
        ("ro++".into(), Err("read-only variable")),
        ("--ro".into(), Err("read-only variable")),
        ("0 && n++ || ++n && 0 || n".into(), Ok(1)),
        (format!("big = {max}, big++"), Err(OVERFLOW)),
        (format!("0 && big++ || {max}"), Ok(1)),
        ("2 + 3 ** 2 ** 2 * 2".into(), Ok(164)),
        ("-2 ** 2".into(), Ok(4)),
        ("2 ** 64".into(), Err(OVERFLOW)),
        ("1 ** 4294967296".into(), Err("exponent out of range")),
        ("2 ** -1".into(), Err("exponent out of range")),
        ("2#101".into(), Ok(5)),
        ("16#fF".into(), Ok(255)),
        ("36#Z + 37#Z".into(), Ok(96)),
        ("64#a + 64#A + 64#@ + 64#_".into(), Ok(171)),
        ("1#0".into(), Err("invalid arithmetic base")),
        ("65#0".into(), Err("invalid arithmetic base")),
        ("2#2".into(), Err("invalid number")),
        ("2#".into(), Err("invalid number")),
        ("16#8000000000000000".into(), Err("invalid number")),
        ("based".into(), Ok(-31)),
        ("loop".into(), Err("expression nested too deeply")),
        (format!("{}1{}", "(".repeat(300), ")".repeat(300)), Err("expression nested too deeply")),
        (format!("{}1", "-".repeat(300)), Err("expression nested too deeply")),
        ("run".into(), Err("syntax error: operand expected")),
        ("sub".into(), Err("syntax error: operand expected")),
        ("n[0] + n[1]".into(), Ok(7)),
        ("a[1] = 4, a[a[1]-3]++, a[1]".into(), Ok(5)),
        ("a[9] = 1, a[n] = 2, n[0] + a[7]".into(), Ok(9)),
        ("a[-1] = 2".into(), Err("bad array subscript")),
        ("a[-1] + 1".into(), Ok(1)),
        ("0 && a[1/0] || a[1/0]".into(), Err("division by zero")),
        ("n[0".into(), Err("syntax error: missing \"]\"")),
        ("n[]".into(), Err("syntax error: operand expected")),
        ("1[0]".into(), Err("syntax error")),
        ("\"n\" + \"1\"".into(), Ok(8)),
        ("1 ? 2, 3 : 4".into(), Ok(3)),
        ("(1, 2)".into(), Ok(2)),
        ("1 + n = 2".into(), Err("syntax error")),
    ];
    for (expr, want) in rows {
        let mut sh = Shell::default();
        for (name, value) in [
            ("n", "7"),
            ("e", ""),
            ("pad", "  7\t"),
            ("neg", "-4"),
            ("plus", "+7"),
            ("hex", "0xff"),
            ("bad", "abc"),
            ("expr", "1+2"),
            ("ro", "1"),
            ("based", "-16#1f"),
            ("loop", "1 + loop"),
            ("run", "$(echo 1)"),
            ("sub", "n[`echo 0`]"),
        ] {
            sh.set_var(name.as_bytes(), value.as_bytes().to_vec()).expect("set");
        }
        sh.vars.get_mut(&b"ro"[..]).expect("ro").readonly = true;
        assert_eq!(eval(&mut sh, expr.as_bytes()), want, "{expr:?}");
    }
}

#[test]
fn a_side_that_is_not_taken_does_not_assign() {
    let mut sh = Shell::default();
    assert_eq!(eval(&mut sh, b"0 && (x = 5)"), Ok(0));
    assert_eq!(sh.var(b"x"), None);
    assert_eq!(eval(&mut sh, b"1 ? (y = 6) : (z = 7)"), Ok(6));
    assert_eq!((sh.var(b"y"), sh.var(b"z")), (Some(&b"6"[..]), None));
}

#[test]
fn the_l2_forms_are_off_in_posix_mode() {
    let mut sh = Shell::default();
    sh.options.posix = true;
    sh.set_var(b"n", b"5".to_vec()).expect("set");
    sh.set_var(b"e", b"1+2".to_vec()).expect("set");
    for expr in ["n++", "1, 2", "(1, 2)", "2 ** 3", "16#f", "e", "n[0]", "\"1\""] {
        assert!(eval(&mut sh, expr.as_bytes()).is_err(), "{expr}");
    }
    assert_eq!(eval(&mut sh, b"--n + n--1"), Ok(11), "a sign and an operator");
}
