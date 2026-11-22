use super::logical;

#[test]
fn logical_paths() {
    let table: [(&str, &str, Option<&str>); 12] = [
        ("/a/b", "c", Some("/a/b/c")),
        ("/a/b", "..", Some("/a")),
        ("/a/b", "../c", Some("/a/c")),
        ("/a/b", "./c/.", Some("/a/b/c")),
        ("/a/b", "/x//y/", Some("/x/y")),
        ("/a/b", "../..", Some("/")),
        ("/a", "../../..", Some("/")),
        ("/", ".", Some("/")),
        ("/a/link", "..", Some("/a")),
        ("", "x", Some("/x")),
        ("/", "etc/../tmp", Some("/tmp")),
        ("/", "_no_such_/../etc", None),
    ];
    for (pwd, dest, want) in table {
        let got = logical(pwd.as_bytes(), dest.as_bytes());
        assert_eq!(got, want.map(|want| want.as_bytes().to_vec()), "pwd {pwd:?} dest {dest:?}");
    }
}
