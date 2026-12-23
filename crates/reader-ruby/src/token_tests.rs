use ikarita_model::tokens::count;

/// The leaves of the tree of tree-sitter, with the missing ones.
fn leaves(source: &str) -> usize {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_ruby::LANGUAGE.into())
        .expect("grammar");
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

/// Random texts of pieces of Ruby code, strings, heredocs and symbols.
fn texts() -> Vec<String> {
    const PIECES: [&str; 40] = [
        "a", "1", "1r", "0x1F", "1.5e3", "\"", "'", "`", "#{", "}", "{", "(", ")", "[", "]", "<",
        ">", "/", "#", "=begin\n", "\n=end\n", "\\", "<<~X\n", "\nX\n", "::", "Foo", ":sym", "@a",
        "$b", " ", "\n", ";", ",", "class", "module", "end", "do", "|x|", "é", "%w[",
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
            let length = 1 + next() % 30;
            (0..length)
                .map(|_| PIECES[usize::try_from(next() % 40).unwrap_or(0)])
                .collect()
        })
        .collect()
}

#[test]
fn the_count_is_never_lower_than_the_leaves_of_the_tree() {
    for text in texts() {
        assert!(count(text.as_bytes()) >= leaves(&text), "{text:?}");
    }
}

#[test]
fn a_word_is_one_token_and_a_sign_is_two() {
    assert_eq!(count(b"Order.find"), 1 + 2 + 1);
    assert_eq!(count(b"  \n"), 0);
}
