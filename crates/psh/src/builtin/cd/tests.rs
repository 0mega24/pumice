use super::logical;

#[test]
fn logical_paths() {
    let table: [(&str, &str, &str); 10] = [
        ("/a/b", "c", "/a/b/c"),
        ("/a/b", "..", "/a"),
        ("/a/b", "../c", "/a/c"),
        ("/a/b", "./c/.", "/a/b/c"),
        ("/a/b", "/x//y/", "/x/y"),
        ("/a/b", "../..", "/"),
        ("/a", "../../..", "/"),
        ("/", ".", "/"),
        ("/a/link", "..", "/a"),
        ("", "x", "/x"),
    ];
    for (pwd, dest, want) in table {
        let got = logical(pwd.as_bytes(), dest.as_bytes());
        assert_eq!(got, want.as_bytes(), "pwd {pwd:?} dest {dest:?}");
    }
}
