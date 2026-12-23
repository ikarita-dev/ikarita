use ikarita_model::tokens::count;

/// The leaves of the tree of tree-sitter, with the missing ones.
fn leaves(language: tree_sitter::Language, source: &str) -> usize {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&language).expect("grammar");
    let tree = parser.parse(source, None).expect("a tree");
    let mut cursor = tree.walk();
    let mut leaves = 0;
    loop {
        if cursor.node().child_count() == 0 {
            leaves += 1;
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return leaves;
            }
        }
    }
}

/// Random texts of pieces of code, templates, regular expressions and JSX.
fn texts() -> Vec<String> {
    const PIECES: [&str; 40] = [
        "a", "1", "1n", "0x1F", "1.5e3", "\"", "'", "`", "${", "}", "{", "(", ")", "[", "]", "<",
        ">", "/", "//", "/*", "*/", "\\", "\\u0041", "=>", "<div>", "</div>", "&amp;", "&", " ",
        "\n", ";", ",", "import", "from", "\"./x\"", "é", "π", "#", "@", "?.",
    ];
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    (0..400)
        .map(|_| {
            let length = 1 + next() % 60;
            (0..length)
                .map(|_| PIECES[usize::try_from(next() % 40).unwrap_or(0)])
                .collect()
        })
        .collect()
}

#[test]
fn the_count_is_never_lower_than_the_leaves() {
    let languages: [tree_sitter::Language; 3] = [
        tree_sitter_javascript::LANGUAGE.into(),
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        tree_sitter_typescript::LANGUAGE_TSX.into(),
    ];
    let mut fixed: Vec<String> = [
        "f(",
        "a<",
        "async(",
        "`${",
        "<p>Don't & stop</p>",
        "/a\\/b/gi",
        "x = 1n + 0b1010",
        "const s = \"\\x41\\u{1F600}\";",
        "import(\"./a\").then()",
        "a?.b ?? c",
    ]
    .map(str::to_owned)
    .to_vec();
    fixed.extend(texts());
    for text in &fixed {
        for language in &languages {
            let leaves = leaves(language.clone(), text);
            assert!(
                count(text.as_bytes()) >= leaves,
                "{text:?}: {} < {leaves}",
                count(text.as_bytes())
            );
        }
    }
}

#[test]
fn spaces_count_nothing_and_a_word_counts_one() {
    assert_eq!(count(b"  \n\t"), 0);
    assert_eq!(count(b"import"), 1);
    assert_eq!(count(b"a.b"), 4);
    assert_eq!(count("π".as_bytes()), 1);
}
