//! Tests of the psh binary.

#[cfg(test)]
mod tests {
    use std::process::{Command, Output};

    fn psh(args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_psh"))
            .args(args)
            .output()
            .expect("psh must start")
    }

    #[test]
    fn version_prints_name_and_version() {
        let out = psh(&["--version"]);
        assert_eq!(out.status.code(), Some(0), "--version must succeed");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            concat!("psh (pumice) ", env!("CARGO_PKG_VERSION"), "\n"),
            "--version output",
        );
    }

    #[test]
    fn unknown_argument_is_a_usage_error() {
        let out = psh(&["--nope"]);
        assert_eq!(out.status.code(), Some(2), "unknown argument must exit 2");
        assert!(out.stdout.is_empty(), "nothing on stdout");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "psh: --nope: option not supported yet\n",
            "error text"
        );
    }

    #[test]
    fn no_arguments_exits_zero() {
        assert_eq!(psh(&[]).status.code(), Some(0), "no arguments must exit 0");
    }
}
