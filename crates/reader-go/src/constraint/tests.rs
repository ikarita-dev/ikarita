use super::{file_is_built, header};

fn built(name: &str, text: &str) -> bool {
    file_is_built(name, &header(text))
}

#[test]
fn the_name_of_a_file_can_hold_a_system_and_a_processor() {
    for name in [
        "x.go",
        "linux.go",
        "darwin.go",
        "x_linux.go",
        "x_amd64.go",
        "x_linux_amd64.go",
        "x_linux_test.go",
        "x_unix.go",
        "x_foo_amd64.go",
        "darwin_amd64.go",
        "x_linux_foo.go",
    ] {
        assert!(built(name, "package x\n"), "{name}");
    }
    for name in [
        "x_darwin.go",
        "x_arm64.go",
        "x_linux_arm64.go",
        "x_darwin_amd64.go",
        "x_windows_test.go",
        "x_js_wasm.go",
    ] {
        assert!(!built(name, "package x\n"), "{name}");
    }
}

#[test]
fn a_go_build_line_counts_before_the_package_clause() {
    for expression in [
        "linux",
        "!darwin",
        "unix && cgo",
        "(darwin || linux) && !arm64",
        "go1.21",
        "!ignore",
    ] {
        let text = format!("// Copyright\n\n//go:build {expression}\n\npackage x\n");
        assert!(built("x.go", &text), "{expression}");
    }
    for expression in [
        "ignore", "darwin", "!linux", "linux &&", "(linux", "a b", "!go1.18",
    ] {
        let text = format!("/* a\n b */\n//go:build {expression}\n\npackage x\n");
        assert!(!built("x.go", &text), "{expression}");
    }
    assert!(!built(
        "x.go",
        "//go:build linux\n//go:build cgo\n\npackage x\n"
    ));
    assert!(built("x.go", "package x\n\n//go:build ignore\n"));
    assert!(built("x.go", "/*\n//go:build ignore\n*/\npackage x\n"));
}

#[test]
fn an_old_build_line_counts_only_with_an_empty_line_after_it() {
    assert!(!built("x.go", "// +build ignore\n\npackage x\n"));
    assert!(built("x.go", "// +build ignore\npackage x\n"));
    assert!(built("x.go", "// +build darwin linux,cgo\n\npackage x\n"));
    assert!(!built(
        "x.go",
        "// +build linux\n// +build !amd64\n\npackage x\n"
    ));
    // `//go:build` wins.
    assert!(built(
        "x.go",
        "//go:build linux\n// +build darwin\n\npackage x\n"
    ));
}

#[test]
fn an_expression_with_many_brackets_stops() {
    let text = format!("//go:build {}linux\n\npackage x\n", "(".repeat(100_000));
    assert!(!built("x.go", &text));
}

#[test]
fn the_package_clause_gives_the_name() {
    let name = |text: &str| header(text).package;
    assert_eq!(name("// A.\npackage a // b\n"), Some("a".to_owned()));
    assert_eq!(
        name("\u{feff}/* A */ package a;import \"x\"\n"),
        Some("a".to_owned())
    );
    assert_eq!(name("packages a\n"), None);
    assert_eq!(name(""), None);
}
