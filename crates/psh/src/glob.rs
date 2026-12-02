//! Pathname expansion (XCU 2.6.6), with `**/` and the qualifiers of zsh (0008 L3).

use std::ffi::OsStr;
use std::fs::Metadata;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::expand::is_pattern;
use crate::field::{Field, Origin};
use crate::pattern::{MARKS, Pattern};
use crate::shell::Options;

/// The qualifiers that end a pattern as `(..)`.
#[derive(Debug, Default)]
struct Qualifiers {
    /// `.` `/` `@` or `*`: the types that a path must all have.
    kinds: Vec<u8>,

    /// `N`: no match gives no field.
    null: bool,

    /// The sort keys (`n`, `m` or `L`), each with whether it is `O`, the reverse of `o`. The first
    /// key sorts first; the next ones order what it leaves equal.
    order: Vec<(u8, bool)>,

    /// `[n]` or `[n,m]`, counted from 1, or from the end when negative.
    range: Option<(i64, i64)>,
}

impl Qualifiers {
    fn parse(text: &[u8]) -> Result<Self, String> {
        let mut found = Self::default();
        let mut rest = text;
        while let Some((&c, tail)) = rest.split_first() {
            rest = tail;
            match c {
                b'.' | b'/' | b'@' | b'*' => found.kinds.push(c),
                b'N' => found.null = true,
                b'o' | b'O' => match rest.split_first() {
                    Some((&key @ (b'n' | b'm' | b'L'), after)) => {
                        found.order.push((key, c == b'O'));
                        rest = after;
                    }
                    _ => return Err("bad sort key".to_owned()),
                },
                b'[' => {
                    let end = rest.iter().position(|&b| b == b']').ok_or("missing `]`")?;
                    let digits = String::from_utf8_lossy(rest.get(..end).unwrap_or_default());
                    let numbers: Result<Vec<i64>, _> = digits.split(',').map(str::parse).collect();
                    found.range = match numbers.as_deref() {
                        Ok(&[n]) => Some((n, n)),
                        Ok(&[n, m]) => Some((n, m)),
                        _ => return Err("bad range".to_owned()),
                    };
                    rest = rest.get(end + 1..).unwrap_or_default();
                }
                b'^' | b'-' => return Err("`^` and `-` are not supported".to_owned()),
                _ => return Err(format!("unknown file attribute: {}", char::from(c))),
            }
        }
        Ok(found)
    }

    /// The paths that have the type, in the order and range of the qualifiers.
    fn apply(&self, paths: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
        let wanted = |m: &Metadata| {
            self.kinds.iter().all(|kind| match kind {
                b'.' => m.is_file(),
                b'/' => m.is_dir(),
                b'@' => m.is_symlink(),
                _ => m.is_file() && m.mode() & 0o111 != 0,
            })
        };
        let mut found: Vec<_> = paths
            .into_iter()
            .filter_map(|path| Some((std::fs::symlink_metadata(to_path(&path)).ok()?, path)))
            .filter(|(meta, _)| wanted(meta))
            .collect();
        let raw = |m: &Metadata, key: u8| match key {
            b'm' => m.mtime().saturating_mul(1_000_000_000).saturating_add(m.mtime_nsec()),
            _ => i64::try_from(m.len()).unwrap_or(i64::MAX),
        };
        found.sort_by(|(a, pa), (b, pb)| {
            let by_key = self.order.iter().map(|&(key, upper)| {
                let order = if key == b'n' { pa.cmp(pb) } else { raw(a, key).cmp(&raw(b, key)) };
                // `om` is the newest first (zsh): the other keys give the smallest first.
                if upper == (key == b'm') { order } else { order.reverse() }
            });
            by_key.into_iter().find(|order| order.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
        });
        found.into_iter().map(|(_, path)| path).collect()
    }

    /// The part of `found` that `[n,m]` names; all of it with no range.
    fn slice(&self, found: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
        let Some((first, last)) = self.range else {
            return found;
        };
        let len = i64::try_from(found.len()).unwrap_or(i64::MAX);
        let at = |n: i64| if n < 0 { len.saturating_add(n).saturating_add(1) } else { n };
        let (from, to) = (at(first).max(1), at(last).min(len));
        let skip = usize::try_from(from.saturating_sub(1)).unwrap_or(0);
        let take = usize::try_from(to.saturating_sub(from).saturating_add(1)).unwrap_or(0);
        found.into_iter().skip(skip).take(take).collect()
    }
}

/// The qualifiers at the end of `bytes` and the length of the pattern before them. They are the
/// text `(..)` of the word (not from an expansion) after a pattern character that is not quoted,
/// with the characters that the parser takes for it. With `extended`, a group is none.
fn split_qualifiers<'a>(
    bytes: &'a [u8],
    origin: &[Origin],
    extended: bool,
) -> Option<(usize, &'a [u8])> {
    let open = bytes.iter().rposition(|&b| b == b'(')?;
    let inner = bytes.get(open + 1..)?.strip_suffix(b")")?;
    let plain = |b: &u8| b.is_ascii_alphanumeric() || b".@*/^-[],!".contains(b);
    let before = open.checked_sub(1).and_then(|at| bytes.get(at).zip(origin.get(at)));
    let group = extended && before.is_some_and(|(b, &o)| o != Origin::Quoted && MARKS.contains(b));
    let literal = origin.get(open..)?.iter().all(|&o| o == Origin::Literal);
    let pattern = bytes
        .iter()
        .zip(origin)
        .take(open)
        .any(|(&b, &o)| o != Origin::Quoted && matches!(b, b'*' | b'?' | b']'));
    let found = literal && pattern && !group && !inner.is_empty() && inner.iter().all(plain);
    found.then_some((open, inner))
}

/// The fields for the paths that match `pattern`, sorted by bytes (or as the qualifiers say), each
/// with the origin `Quoted` so that no later step reads them as a pattern. `None` when nothing
/// matches and the pattern stays as it is; an empty list when nothing matches and `nullglob` or
/// `N` is on. An error for a qualifier that is not supported.
pub(crate) fn expand(pattern: &Field, options: &Options) -> Result<Option<Vec<Field>>, String> {
    // The glob options have no effect in posix mode (0034), also when it came after them.
    let posix = Options { posix: true, bytes: options.bytes, ..Options::default() };
    let options = if options.posix { &posix } else { options };
    let (bytes, origin) = pattern.parts();
    let split = split_qualifiers(bytes, origin, options.extended()).filter(|_| !options.posix);
    let qualifiers = split.map(|(_, text)| Qualifiers::parse(text)).transpose()?;
    let cut = split.map_or(bytes.len(), |(open, _)| open);
    let trailing_slash = bytes.get(..cut).and_then(<[u8]>::last) == Some(&b'/');
    let mut paths = matching(bytes.get(..cut).unwrap_or_default(), origin, options);
    // As in zsh, a range that leaves nothing of the matches is not "no match".
    let mut matched = !paths.is_empty();
    if let Some(qualifiers) = &qualifiers {
        paths = qualifiers.apply(paths);
        matched = !paths.is_empty();
        paths = qualifiers.slice(paths);
    }
    if paths.is_empty() {
        let null = options.nullglob || qualifiers.is_some_and(|q| q.null);
        return Ok((matched || null).then(Vec::new));
    }
    Ok(Some(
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
            .collect(),
    ))
}

/// The sorted paths that match `bytes` (with the `origin` of each byte).
fn matching(bytes: &[u8], origin: &[Origin], options: &Options) -> Vec<Vec<u8>> {
    let root = bytes.iter().take_while(|&&b| b == b'/').count();
    let trailing_slash = bytes.last() == Some(&b'/');
    let mut paths = vec![bytes.iter().take(root).copied().collect::<Vec<u8>>()];
    let mut components = vec![Field::default()];
    let mut field = Field::default();
    for (&b, &o) in bytes.iter().zip(origin) {
        field.push(&[b], o);
    }
    // A `/` in a group does not end the component (bash).
    let whole = Pattern::new(&field, options);
    for (index, (&b, &o)) in bytes.iter().zip(origin).enumerate().skip(root) {
        match (b, components.last_mut()) {
            (b'/', _) if !whole.in_group(index) => components.push(Field::default()),
            (_, Some(last)) => last.push(&[b], o),
            _ => {}
        }
    }
    components.retain(|c| !c.parts().0.is_empty());
    // True when the last component was matched against a folder listing: its names exist, even in a
    // folder without search permission.
    let mut listed = false;
    let mut after_recursion = false;
    for (index, component) in components.iter().enumerate() {
        let name = component.parts().0;
        let last = index + 1 == components.len() && !trailing_slash;
        let quoted = component.parts().1.contains(&Origin::Quoted);
        listed = is_pattern(component, options);
        let recursive = name == b"**" && !quoted && !options.posix && (!last || options.globstar);
        // `**/**/` is `**/`: a repeat only makes the same paths again.
        if recursive && after_recursion && !last {
            continue;
        }
        let after = std::mem::replace(&mut after_recursion, recursive && !last);
        paths = if recursive {
            listed = true;
            paths.iter().flat_map(|dir| below(dir, options.dotglob, last, !after)).collect()
        } else if listed {
            let matcher = Pattern::new(component, options)
                .folded(options.nocaseglob)
                .hiding(!options.dotglob);
            paths.iter().flat_map(|dir| children(dir, name, &matcher, options.dotglob)).collect()
        } else {
            paths.into_iter().map(|dir| join(dir, name)).collect()
        };
        paths.sort_unstable();
        paths.dedup();
    }
    paths.retain(|path| {
        if listed && !trailing_slash {
            return true;
        }
        // Not `to_path`: an empty path (the start of `**/`) is no folder.
        let path = Path::new(OsStr::from_bytes(path));
        if trailing_slash { path.is_dir() } else { path.symlink_metadata().is_ok() }
    });
    paths.sort_unstable();
    paths.dedup();
    paths
}

/// `dir` and the folders below it, or with `files` the names below it, and with `slash` also `dir/`
/// (not after another `**`, bash). A link to a folder is
/// not entered, and a folder that starts with `.` only with `dotglob`.
fn below(dir: &[u8], dotglob: bool, files: bool, slash: bool) -> Vec<Vec<u8>> {
    let mut found = Vec::new();
    // An explicit stack: a deep tree does not overflow the call stack.
    let mut stack = vec![dir.to_vec()];
    while let Some(folder) = stack.pop() {
        // `dir/**` also gives `dir/`, but `**` alone does not give the current folder.
        if !files || folder != dir {
            found.push(folder.clone());
        } else if !dir.is_empty() {
            found.push(if slash { join(folder.clone(), b"") } else { folder.clone() });
        }
        let Ok(entries) = std::fs::read_dir(to_path(&folder)) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().as_bytes().to_vec();
            if name.first() == Some(&b'.') && !dotglob {
                continue;
            }
            let path = join(folder.clone(), &name);
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                stack.push(path);
            } else if files {
                found.push(path);
            }
        }
    }
    found
}

/// The paths `dir/name` for each entry of `dir` that `pattern` matches. A leading `.` in a name
/// needs a leading `.` in the component (`name`), or `dotglob`; a pattern with groups finds it itself.
fn children(dir: &[u8], name: &[u8], pattern: &Pattern, dotglob: bool) -> Vec<Vec<u8>> {
    let Ok(entries) = std::fs::read_dir(to_path(dir)) else {
        return Vec::new();
    };
    let dot = name.first() == Some(&b'.') && !pattern.grouped();
    let hidden = dot || dotglob || pattern.grouped();
    // `read_dir` omits these two, but a pattern with no group that starts with `.` can match them.
    let specials: &[&[u8]] = if dot { &[b".", b".."] } else { &[] };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().as_bytes().to_vec())
        .chain(specials.iter().map(|s| s.to_vec()))
        .filter(|entry| (hidden || entry.first() != Some(&b'.')) && pattern.matches(entry))
        .map(|entry| join(dir.to_vec(), &entry))
        .collect()
}

/// The path of `bytes`; the current folder for an empty one.
fn to_path(bytes: &[u8]) -> &Path {
    if bytes.is_empty() { Path::new(".") } else { Path::new(OsStr::from_bytes(bytes)) }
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
