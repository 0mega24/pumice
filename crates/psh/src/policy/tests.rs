use super::*;

// A file that root owns can not be made by a test.
#[test]
fn the_owner_is_checked_before_the_text() {
    let passwd = Path::new("/etc/passwd");
    // Root, but not in a build sandbox.
    let owner = fs::metadata(passwd).expect("metadata").uid();
    for (wanted, want) in [(owner, "line 1: not valid TOML"), (owner + 1, "not owned by user")] {
        let refused = add(passwd, wanted, &mut Vec::new()).expect_err("refused");
        assert!(refused.starts_with(&format!("/etc/passwd: {want}")), "{refused}");
    }
}

// Nothing reads the filter name yet, so no run of the shell shows its default.
#[test]
fn a_profile_names_the_default_seccomp_filter() {
    let mut profiles = Vec::new();
    parse("profile.a={}", &mut profiles).expect("parsed");
    assert_eq!(profiles.first().map(|profile| profile.seccomp.as_str()), Some("default"));
}
