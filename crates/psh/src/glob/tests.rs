use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::expand;
use crate::field::{Field, Origin};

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
        expand(&field).iter().map(|f| f.parts().0[skip..].to_vec()).collect()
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
