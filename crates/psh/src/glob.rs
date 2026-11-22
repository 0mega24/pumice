//! Pathname expansion (XCU 2.6.6).

use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::expand::is_pattern;
use crate::field::{Field, Origin};
use crate::pattern::Pattern;

/// The paths that match `field`, sorted by bytes, each as one field with the origin `Quoted` so
/// that no later step reads them as a pattern. Empty when nothing matches.
pub(crate) fn expand(pattern: &Field) -> Vec<Field> {
    let (bytes, origin) = pattern.parts();
    let root = bytes.iter().take_while(|&&b| b == b'/').count();
    let trailing_slash = bytes.last() == Some(&b'/');
    let mut paths = vec![bytes.iter().take(root).copied().collect::<Vec<u8>>()];
    let mut components = vec![Field::default()];
    for (&b, &o) in bytes.iter().zip(origin).skip(root) {
        match (b, components.last_mut()) {
            (b'/', _) => components.push(Field::default()),
            (_, Some(last)) => last.push(&[b], o),
            _ => {}
        }
    }
    // True when the last component was matched against a folder listing: its names exist, even in a
    // folder without search permission.
    let mut listed = false;
    for component in components.iter().filter(|c| !c.parts().0.is_empty()) {
        let name = component.parts().0;
        listed = is_pattern(component);
        paths = if listed {
            let matcher = Pattern::new(component);
            paths.iter().flat_map(|dir| children(dir, name, &matcher)).collect()
        } else {
            paths.into_iter().map(|dir| join(dir, name)).collect()
        };
    }
    paths.retain(|path| {
        if listed && !trailing_slash {
            return true;
        }
        let path = Path::new(std::ffi::OsStr::from_bytes(path));
        if trailing_slash { path.is_dir() } else { path.symlink_metadata().is_ok() }
    });
    paths.sort_unstable();
    paths
        .into_iter()
        .map(|path| {
            let mut found = Field::default();
            found.push(&path, Origin::Quoted);
            if trailing_slash {
                found.push(b"/", Origin::Quoted);
            }
            found
        })
        .collect()
}

/// The paths `dir/name` for each entry of `dir` that `pattern` matches. A leading `.` in a name
/// needs a leading `.` in the component (`name`).
fn children(dir: &[u8], name: &[u8], pattern: &Pattern) -> Vec<Vec<u8>> {
    let target =
        if dir.is_empty() { Path::new(".") } else { Path::new(std::ffi::OsStr::from_bytes(dir)) };
    let Ok(entries) = std::fs::read_dir(target) else {
        return Vec::new();
    };
    let dot = name.first() == Some(&b'.');
    // `read_dir` omits these two, but a pattern that starts with `.` can match them.
    let specials: &[&[u8]] = if dot { &[b".", b".."] } else { &[] };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().as_bytes().to_vec())
        .chain(specials.iter().map(|s| s.to_vec()))
        .filter(|entry| (dot || entry.first() != Some(&b'.')) && pattern.matches(entry))
        .map(|entry| join(dir.to_vec(), &entry))
        .collect()
}

/// `dir` and `name` with one `/` between, and none after an empty `dir`.
fn join(mut dir: Vec<u8>, name: &[u8]) -> Vec<u8> {
    if !dir.is_empty() && dir.last() != Some(&b'/') {
        dir.push(b'/');
    }
    dir.extend_from_slice(name);
    dir
}

#[cfg(test)]
mod tests;
