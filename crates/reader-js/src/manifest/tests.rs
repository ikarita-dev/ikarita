use super::Package;

#[test]
fn the_keys_of_a_package() {
    let text = br#"{
  "name": "@shop/web",
  "description": "The web shop.",
  "main": "./lib/main.js",
  "bin": { "shop": "./bin/shop.js" },
  "dependencies": {
    "next": "^16.0.0",
    "@shop/money": "workspace:*"
  },
  "devDependencies": { "vite": "^7" },
  "scripts": { "start": "node main.mjs", "n": 1 },
}"#;
    let package = Package::read("web/package.json", text);
    assert!(package.readable);
    assert_eq!(package.name.as_deref(), Some("@shop/web"));
    assert_eq!(package.description, Some(("The web shop.".to_owned(), 3)));
    assert_eq!(package.field("main"), Some("./lib/main.js"));
    assert!(package.has_entry && package.has_bin);
    assert_eq!(package.bin, ["./bin/shop.js"]);
    assert_eq!(package.lists[0][1].name, "@shop/money");
    assert_eq!(package.lists[0][1].line, 8);
    assert!(package.names("vite"));
    assert_eq!(package.scripts, ["node main.mjs"]);
}

#[test]
fn a_file_that_cannot_be_read_counts_as_an_empty_object() {
    for text in [
        &b"{ \"name\": {{name}} }"[..],
        b"\xff\xfe",
        b"[1]",
        "[".repeat(2_000).as_bytes(),
    ] {
        let package = Package::read("p/package.json", text);
        assert!(!package.readable);
        assert_eq!(package.name, None);
    }
    let package = Package::read("p/package.json", b"\xEF\xBB\xBF{\"name\":\"a\"}");
    assert_eq!(package.name.as_deref(), Some("a"));
}
