use super::count;

#[test]
fn each_kind_of_token_counts_one() {
    assert_eq!(count(b""), 0);
    assert_eq!(count(b"package g\n"), 2);
    assert_eq!(count(b"x := 1.5e3"), 6);
    assert_eq!(count(b"fmt.Println(a)"), 6);
    assert_eq!(count(b"s := \"a \\\" // b\" + `raw\n/* x */` + 'r'"), 9);
    assert_eq!(count(b"// a \"comment\n/* a\n`block` */ f()"), 5);
    assert_eq!(count("é := \"日本\"".as_bytes()), 4);
}

#[test]
fn a_string_with_no_end_stops_at_the_end_of_its_line() {
    assert_eq!(count(b"\"a\nb c"), 3);
    assert_eq!(count(b"/* no end"), 1);
}

#[test]
fn the_count_is_never_lower_than_the_tokens_of_go() {
    // `1,` is two tokens; operators of two bytes count two.
    assert_eq!(count("1,".repeat(1000).as_bytes()), 2000);
    assert_eq!(count(b"a<<=b&&c"), 8);
}

#[test]
fn each_escape_in_a_string_or_a_rune_counts_one_more() {
    // tree-sitter makes a node of each escape sequence.
    assert_eq!(count(br#""a\n\t""#), 3);
    assert_eq!(count(br"'\x41'"), 2);
    assert_eq!(count(br#""\"""#), 2);
    assert_eq!(count(b"`\\n`"), 1);
}
