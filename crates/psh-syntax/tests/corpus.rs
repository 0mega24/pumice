//! Lossless and panic-free lexing of the yash, smoosh and own POSIX test files.

#[cfg(test)]
mod tests {
    use psh_syntax::{Token, parse};
    use std::panic::catch_unwind;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn env_dir(name: &str) -> PathBuf {
        let value = std::env::var_os(name)
            .unwrap_or_else(|| panic!("{name} must be set (`nix develop` sets it)"));
        PathBuf::from(value)
    }

    fn files_in(dir: &Path, only_sh: bool, out: &mut Vec<PathBuf>) {
        let entries = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("cannot read folder {}: {e}", dir.display()));
        for entry in entries {
            let path = entry.expect("folder entry must be readable").path();
            if path.is_dir() {
                files_in(&path, only_sh, out);
            } else if !only_sh || path.extension().is_some_and(|e| e == "sh") {
                out.push(path);
            }
        }
    }

    fn joined(src: &str, tokens: &[Token]) -> String {
        tokens
            .iter()
            .map(|t| src.get(t.span.start..t.span.end).unwrap_or("<bad span>"))
            .collect()
    }

    /// Checks the whole file and the prefix that ends at each `stride`-th line break; gives the
    /// failure messages.
    fn check_file(path: &Path, stride: usize) -> Vec<String> {
        let bytes = std::fs::read(path).expect("corpus file must be readable");
        let src = String::from_utf8_lossy(&bytes).into_owned();
        let name = path.display();
        let mut failures = Vec::new();

        let mut ends: Vec<usize> = src
            .match_indices('\n')
            .map(|(i, _)| i + 1)
            .skip(stride - 1)
            .step_by(stride)
            .collect();
        if ends.last() != Some(&src.len()) {
            ends.push(src.len());
        }
        for end in ends {
            let prefix = src.get(..end).expect("a line end is a char boundary");
            match catch_unwind(|| parse(prefix)) {
                Err(_) => failures.push(format!("{name}: panic on the prefix of length {end}")),
                Ok(result) => {
                    if joined(prefix, &result.tokens) != prefix {
                        failures.push(format!(
                            "{name}: tokens do not give back the prefix of length {end}"
                        ));
                    }
                }
            }
        }
        failures
    }

    /// Checks the files on a few threads: each prefix is parsed from its start, which costs time in a
    /// debug build.
    fn check_all(files: &[PathBuf], stride: usize) {
        const THREADS: usize = 4;
        assert!(!files.is_empty(), "the corpus must have files");
        let next = AtomicUsize::new(0);
        let failures: Vec<String> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..THREADS)
                .map(|_| {
                    scope.spawn(|| {
                        let mut found = Vec::new();
                        while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                            found.extend(check_file(file, stride));
                        }
                        found
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|w| w.join().expect("worker must not panic"))
                .collect()
        });
        assert!(
            failures.is_empty(),
            "corpus failures:\n{}",
            failures.join("\n")
        );
    }

    /// The yash files are large: a prefix at every line costs about 25 s, at every 8th line about 3 s.
    #[test]
    fn yash_files_lex_losslessly_at_every_eighth_line_prefix() {
        let mut files = Vec::new();
        files_in(&env_dir("PUMICE_YASH_TESTS"), false, &mut files);
        check_all(&files, 8);
    }

    #[test]
    fn smoosh_shell_files_lex_losslessly_at_every_line_prefix() {
        let mut files = Vec::new();
        files_in(
            &env_dir("PUMICE_SMOOSH_TESTS").join("shell"),
            false,
            &mut files,
        );
        check_all(&files, 1);
    }

    #[test]
    fn own_posix_files_lex_losslessly_at_every_line_prefix() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/posix");
        let mut files = Vec::new();
        files_in(&root, true, &mut files);
        check_all(&files, 1);
    }
}
