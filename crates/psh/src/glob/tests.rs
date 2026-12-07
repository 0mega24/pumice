use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::expand;
use crate::field::{Field, Origin};
use crate::shell::Options;

/// A scratch folder that is removed at the end of the test.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("psh-glob-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create scratch folder");
        Self(dir)
    }

    /// The matches of `pattern` under the scratch folder, with the folder cut off.
    fn glob(&self, pattern: &[u8]) -> Vec<Vec<u8>> {
        let mut field = Field::default();
        field.push(self.0.as_os_str().as_bytes(), Origin::Quoted);
        field.push(b"/", Origin::Literal);
        field.push(pattern, Origin::Literal);
        let skip = self.0.as_os_str().len() + 1;
        let found = expand(&field, &Options::default()).unwrap_or_default().unwrap_or_default();
        found.iter().map(|f| f.parts().0[skip..].to_vec()).collect()
    }

    /// The result of `pattern` as one line: names with a space between, `-` when the pattern
    /// stays as it is, `!` and the message for an error. `flags`: n nullglob, d dotglob, c nocaseglob,
    /// g globstar, p posix, e extglob.
    fn show(&self, pattern: &str, flags: &str) -> String {
        let mut field = Field::default();
        field.push(self.0.as_os_str().as_bytes(), Origin::Quoted);
        field.push(b"/", Origin::Literal);
        field.push(pattern.as_bytes(), Origin::Literal);
        let on = |c| flags.contains(c);
        let mut options = Options {
            nullglob: on('n'),
            dotglob: on('d'),
            nocaseglob: on('c'),
            globstar: on('g'),
            posix: on('p'),
            ..Options::default()
        };
        options.set_named(b"extglob", on('e'));
        let skip = self.0.as_os_str().len() + 1;
        match expand(&field, &options) {
            Err(message) => format!("!{message}"),
            Ok(None) => "-".to_owned(),
            Ok(Some(found)) => found
                .iter()
                .map(|f| {
                    String::from_utf8_lossy(f.parts().0.get(skip..).unwrap_or_default())
                        .into_owned()
                })
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Cleanup only: a folder left behind in the temp dir is harmless.
        std::fs::set_permissions(self.0.join("d"), std::fs::Permissions::from_mode(0o755)).ok();
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn matches_sort_by_bytes_not_locale() {
    let dir = Scratch::new("sort");
    for name in ["b", "B", "a", "_", "1"] {
        std::fs::write(dir.0.join(name), "").expect("create file");
    }
    assert_eq!(
        dir.glob(b"*"),
        [b"1".to_vec(), b"B".to_vec(), b"_".to_vec(), b"a".to_vec(), b"b".to_vec()]
    );
}

#[test]
fn a_name_that_is_not_utf8_matches() {
    let dir = Scratch::new("bytes");
    std::fs::write(dir.0.join(OsStr::from_bytes(b"x\xff")), "").expect("create file");
    assert_eq!(dir.glob(b"x?"), [b"x\xff".to_vec()]);
}

#[test]
fn a_folder_that_can_not_be_read_gives_no_match() {
    let dir = Scratch::new("denied");
    std::fs::create_dir(dir.0.join("d")).expect("create folder");
    std::fs::write(dir.0.join("d/f"), "").expect("create file");
    std::fs::set_permissions(dir.0.join("d"), std::fs::Permissions::from_mode(0o000))
        .expect("chmod");
    if std::fs::read_dir(dir.0.join("d")).is_ok() {
        return; // root reads any folder
    }
    assert_eq!(dir.glob(b"d/*").len(), 0);
}

/// Pattern, flags (see `Scratch::show`), result. The files: a b c d e t.md with sizes 3 1 2 4 0 5
/// and times 2 4 1 3 6 5; `e` runs; `l` links to `a`; `s/x.md`; `.h/y.md`. A last `**` also gives
/// the scratch folder itself, as an empty name at the start; after another `**` it has no slash
/// (bash: `s/**/**` gives `s`, not `s/`).
const ROWS: &[(&str, &str, &str)] = &[
    ("*(.)", "", "a b c d e t.md"),
    ("*(/)", "", "s"),
    ("*(@)", "", "l"),
    ("*(*)", "", "e"),
    ("*(.on)", "", "a b c d e t.md"),
    ("*(.On)", "", "t.md e d c b a"),
    ("*(.om)", "", "e t.md b d a c"),
    ("*(.Om)", "", "c a d b t.md e"),
    ("*(.oL)", "", "e b c a d t.md"),
    ("*(.OL)", "", "t.md d a c b e"),
    ("*(.oL[1])", "", "e"),
    ("*(./N)", "", ""),
    ("*(.oLon)", "", "e b c a d t.md"),
    ("s/**", "g", "s/ s/x.md"),
    ("*", "dp", "a b c d e l s t.md"),
    ("zz*", "np", "-"),
    ("A*", "cp", "-"),
    ("**", "gp", "a b c d e l s t.md"),
    ("*(.oL[2,3])", "", "b c"),
    ("*(.oL[-1])", "", "t.md"),
    ("*(.oL[-2,-1])", "", "d t.md"),
    ("*(.oL[9])", "", ""),
    ("*(.oL[3,2])", "", ""),
    ("*(.oL[0,2])", "", "e b"),
    ("*(.[9223372036854775807,-9223372036854775808])", "", ""),
    ("*(.N)", "", "a b c d e t.md"),
    ("zz*(N)", "", ""),
    ("zz*(.)", "", "-"),
    ("a(.)", "", "-"),
    ("zz*", "", "-"),
    ("zz*", "n", ""),
    ("*(^.)", "", "!`^` and `-` are not supported"),
    ("*(-.)", "", "!`^` and `-` are not supported"),
    ("*(y)", "", "!unknown file attribute: y"),
    ("*(.o)", "", "!bad sort key"),
    ("*(.oq)", "", "!bad sort key"),
    ("*(.[1)", "", "!missing `]`"),
    ("*(.[1,x])", "", "!bad range"),
    ("*(.)", "p", "-"),
    ("**/x.md", "", "s/x.md"),
    ("**/t.md", "", "t.md"),
    ("**/y.md", "", "-"),
    ("**/y.md", "d", ".h/y.md"),
    ("**/t.md", "p", "-"),
    ("s/**/", "", "s/"),
    ("**", "", "a b c d e l s t.md"),
    ("**", "g", " a b c d e l s s/x.md t.md"),
    ("**", "gd", " .h .h/y.md a b c d e l s s/x.md t.md"),
    ("*", "d", ".h a b c d e l s t.md"),
    ("[!A]", "c", "b c d e l s"),
    ("A*", "", "-"),
    ("A*", "c", "a"),
    ("[A-B]", "c", "a b"),
    ("@(a|t.md|.h|.x)", "e", ".h a t.md"),
    (".!(x)", "e", ".h"),
    ("@(.*|b)", "e", ".h b"),
    ("!(a|s)", "e", "b c d e l t.md"),
    ("!(a|s)", "ed", ".h b c d e l t.md"),
    ("?(.)h", "e", ".h"),
    ("@([.]h|*h|?h)", "e", "-"),
    ("*.md(.)", "e", "t.md"),
    ("*(a(b))", "e", "-"),
    ("s/@(x.md|(a)/b|*/x)", "e", "s/x.md"),
    ("@([(]x|s)/x.md", "e", "s/x.md"),
    ("@(\\(x|s)/x.md", "e", "s/x.md"),
    ("@([)]/x|s)/@(x/|x.md)", "e", "s/x.md"),
    ("@(s)/@(x.md|/", "e", "-"),
    ("@(/|s)/x.md", "e", "s/x.md"),
    ("*?(.)", "e", "a b c d e l s t.md"),
    ("s/**/**(.)", "g", "s/x.md"),
    ("**/**", "g", " a b c d e l s s/x.md t.md"),
    ("s/**/**", "g", "s s/x.md"),
];

#[test]
fn qualifiers_recursion_and_options() {
    let dir = Scratch::new("rows");
    let times = [("a", 3, 2), ("b", 1, 4), ("c", 2, 1), ("d", 4, 3), ("e", 0, 6), ("t.md", 5, 5)];
    for (name, size, time) in times {
        let file = std::fs::File::create(dir.0.join(name)).expect("create file");
        file.set_len(size).expect("set size");
        let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000 + time);
        file.set_modified(when).expect("set time");
    }
    std::fs::set_permissions(dir.0.join("e"), std::fs::Permissions::from_mode(0o755))
        .expect("chmod");
    std::os::unix::fs::symlink("a", dir.0.join("l")).expect("link");
    for folder in ["s", ".h"] {
        std::fs::create_dir(dir.0.join(folder)).expect("create folder");
    }
    std::fs::write(dir.0.join("s/x.md"), "").expect("create file");
    std::fs::write(dir.0.join(".h/y.md"), "").expect("create file");
    for &(pattern, flags, want) in ROWS {
        assert_eq!(dir.show(pattern, flags), want, "{pattern} with {flags:?}");
    }
}

#[test]
fn repeated_recursion_is_fast() {
    let dir = Scratch::new("deep");
    let mut folder = dir.0.clone();
    for _ in 0..12 {
        folder.push("d");
        std::fs::create_dir_all(&folder).expect("create folder");
        std::fs::write(folder.join("x"), "").expect("create file");
    }
    let start = std::time::Instant::now();
    let found = dir.show(&format!("{}x", "**/".repeat(12)), "");
    assert!(start.elapsed() < std::time::Duration::from_secs(1), "took {:?}", start.elapsed());
    assert_eq!(found.split(' ').count(), 12);
}

/// In posix mode the glob keeps the locale of the shell: with `bytes`, `?` is one byte of a name.
#[test]
fn bytes_stay_in_posix_mode() {
    let dir = Scratch::new("posix-bytes");
    std::fs::write(dir.0.join("\u{e9}"), "").expect("create file");
    let found = |pattern: &str, posix, bytes| {
        let mut field = Field::default();
        field.push(dir.0.as_os_str().as_bytes(), Origin::Quoted);
        field.push(format!("/{pattern}").as_bytes(), Origin::Literal);
        let options = Options { posix, bytes, ..Options::default() };
        expand(&field, &options).unwrap_or_default().map_or(0, |found| found.len())
    };
    assert_eq!((found("?", true, false), found("?", true, true)), (1, 0));
    assert_eq!((found("??", true, false), found("??", true, true)), (0, 1));
}
