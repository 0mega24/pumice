//! The run loop: reads and runs one complete command at a time (XCU 2.10).

use std::path::Path;

use crate::exec::run_list;
use crate::shell::{Flow, Shell, report_line};

/// Runs the script `src`. Gives the exit status of the shell. A syntax error stops the script
/// with status 2 after the commands before it have run (XCU 2.8.1).
pub(crate) fn run(sh: &mut Shell, src: &str) -> u8 {
    let mut offset = 0;
    loop {
        let next = psh_syntax::parse_next(src, offset);
        if let Some(err) = next.errors.first() {
            report_line(err.line, format_args!("syntax error: {}", err.message));
            return 2;
        }
        let Some(list) = next.command else {
            return sh.status;
        };
        if let Err(Flow::Exit(status)) = run_list(sh, src, &list) {
            return status;
        }
        offset = next.end;
    }
}

/// Runs the script file `path` in a new shell. Gives 127 when the file is not found, 126 when it
/// can not be read, and 2 when it is not valid UTF-8.
pub(crate) fn run_file(path: &Path) -> u8 {
    let name = path.display();
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            let status = if err.kind() == std::io::ErrorKind::NotFound {
                127
            } else {
                126
            };
            report_line(0, format_args!("{name}: {}", crate::sys::error_text(&err)));
            return status;
        }
    };
    let Ok(src) = String::from_utf8(bytes) else {
        report_line(0, format_args!("{name}: the script is not valid UTF-8"));
        return 2;
    };
    run(&mut Shell::default(), &src)
}
