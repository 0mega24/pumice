use super::{entry, entry_index, push_dir};
use crate::shell::Shell;

type Want = Option<Result<usize, ()>>;

fn shell(stack: &[&str], minus: bool, ignore_dups: bool) -> Shell {
    let mut sh = Shell::default();
    sh.options.pushdminus = minus;
    sh.options.pushdignoredups = ignore_dups;
    sh.dirstack = stack.iter().map(|dir| dir.as_bytes().to_vec()).collect();
    sh
}

#[test]
fn entry_operands() {
    // Entry 1 is the last of the stack, so with three entries `-0` is the first one pushed.
    let table: [(&str, bool, Want); 12] = [
        ("+0", false, Some(Ok(0))),
        ("+3", false, Some(Ok(3))),
        ("+4", false, Some(Err(()))),
        ("-0", false, Some(Ok(3))),
        ("-3", false, Some(Ok(0))),
        ("-4", false, Some(Err(()))),
        ("+1", true, Some(Ok(2))),
        ("-1", true, Some(Ok(1))),
        ("~2", true, Some(Ok(2))),
        ("-", false, None),
        ("+x", false, None),
        ("-99999999999999999999999", false, Some(Err(()))),
    ];
    for (operand, minus, want) in table {
        let sh = shell(&["/a", "/b", "/c"], minus, false);
        assert_eq!(entry_index(&sh, operand.as_bytes()), want, "{operand} minus={minus}");
    }
}

#[test]
fn entries_and_duplicates() {
    let mut sh = shell(&["/a", "/b"], false, true);
    assert_eq!(entry(&sh, 1), b"/b");
    assert_eq!(entry(&sh, 2), b"/a");
    assert_eq!(entry(&sh, 3), b"");
    push_dir(&mut sh, b"/a".to_vec());
    assert_eq!(sh.dirstack, [b"/b".to_vec(), b"/a".to_vec()]);
}
