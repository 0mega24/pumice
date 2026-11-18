use super::*;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn noclobber_is_set_and_unset() {
    let mut sh = Shell::default();
    let set = args(&["-C"]);
    let first = parse_options(&set, &mut sh).expect("-C parses");
    assert!(first.operands.is_empty(), "no operand");
    assert!(sh.options.noclobber, "-C sets noclobber");
    let clear = args(&["+C"]);
    let inv = parse_options(&clear, &mut sh).expect("+C parses");
    assert!(inv.operands.is_empty(), "no operand");
    assert!(!sh.options.noclobber, "+C clears noclobber");
}

#[test]
fn letters_set_the_invocation() {
    let mut sh = Shell::default();
    let list = args(&["-sic", "x"]);
    let inv = parse_options(&list, &mut sh).expect("parses");
    assert!(inv.stdin && inv.interactive && inv.command, "all three letters");
    assert_eq!(inv.operands, list.get(1..).unwrap_or_default(), "operands");
}
