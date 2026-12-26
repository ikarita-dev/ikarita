use super::read;

#[test]
fn a_go_mod_gives_its_path_its_version_and_its_ignored_folders() {
    let text = "// the module\nmodule \"example.com/a\" // x\n\ngo 1.99.0\n\ntoolchain go1.99.1\n\nrequire (\n\texample.com/b v1.0.0 // indirect\n)\n\nignore ./web\nignore (\n\tdist\n)\n";
    let found = read(text).expect("a go.mod");
    assert_eq!(found.path, "example.com/a");
    assert_eq!(found.version.as_deref(), Some("1.99.0"));
    for folder in ["web", "web/a", "dist", "x/dist/y"] {
        assert!(found.ignores(folder), "{folder}");
    }
    for folder in ["", "x/web", "website", "distance"] {
        assert!(!found.ignores(folder), "{folder}");
    }
}

#[test]
fn a_broken_go_mod_gives_nothing() {
    for text in [
        "",
        "go 1.27\n",
        "modul example.com/a\n",
        "module example.com/a\nrequire (\n",
        "module\n",
        "module a b\n",
        "module example.com/a\n)\n",
    ] {
        assert!(read(text).is_err(), "{text:?}");
    }
}

#[test]
fn a_fault_has_its_line() {
    let text = "module example.com/a\n\n<<<<<<< HEAD\n";
    assert_eq!(read(text).map_err(|(line, _)| line), Err(Some(3)));
}
