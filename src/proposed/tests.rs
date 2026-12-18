use super::only_exports_from;

#[test]
fn a_barrel_has_only_export_from_after_its_comments() {
    assert!(only_exports_from(
        "// The tables.\n/* All. */\nexport * from \"./users\";\nexport {\n  a,\n  b,\n} from './a'\nexport type { T } from \"./t\";\n"
    ));
    assert!(!only_exports_from(
        "export * from \"./users\";\nexport const a = 1;\n"
    ));
    assert!(!only_exports_from(
        "import a from \"./a\";\nexport { a };\n"
    ));
    assert!(!only_exports_from("// Only a comment.\n"));
}
