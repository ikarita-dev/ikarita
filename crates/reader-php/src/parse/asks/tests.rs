use super::Ask;
use crate::parse::PhpParser;

/// The values of the method `run` of a class with this body.
fn asks(body: &str) -> Vec<Ask> {
    let code = format!(
        "<?php\nnamespace App;\nuse App\\Models\\Order;\nclass A {{ function run(Order $order) {{ {body} }} }}"
    );
    let file = PhpParser::new().expect("a parser").code(&code);
    let mut members = file.inside.members.into_iter();
    let run = members.find(|member| member.name == "run");
    run.expect("the method is there").asks
}

fn words(body: &str) -> Vec<String> {
    let found = asks(body).into_iter().find_map(|ask| match ask {
        Ask::Call(_, _, words, ..) if !words.is_empty() => Some(words),
        _ => None,
    });
    found.unwrap_or_default()
}

#[test]
fn a_chain_is_one_value_after_the_other() {
    let found = asks("$order->lines()->first();");
    assert_eq!(found[0], Ask::Object("App\\Models\\Order".to_owned()));
    assert!(matches!(&found[1], Ask::Call(0, name, ..) if name == "lines"));
    assert!(matches!(&found[2], Ask::Call(1, name, ..) if name == "first"));
    assert_eq!(found.len(), 3);
}

#[test]
fn the_words_name_tables_and_no_value_of_a_query() {
    assert_eq!(
        words("$this->Orders->find()->contain(['Buyers' => ['Cities'], 'Lines']);"),
        ["Buyers", "Buyers.Cities", "Lines"]
    );
    assert!(words("$order->where('email', 'ada@example.org')->get();").is_empty());
    assert!(words("$order->update(['card' => '4111']);").is_empty());
    // A name that the code makes is not the same as no name.
    assert_eq!(words("$this->fetchTable($name);"), [""]);
}

#[test]
fn a_row_of_a_list_is_known_in_the_loop_and_in_a_closure() {
    for body in [
        "foreach ($order->lines as $line) { $line->save(); }",
        "$order->lines->each(function ($line) { $line->save(); });",
    ] {
        let found = asks(body);
        let row = found.iter().position(|ask| matches!(ask, Ask::Row(_)));
        let row = u32::try_from(row.expect("a row")).expect("a small number");
        assert!(
            found
                .iter()
                .any(|ask| matches!(ask, Ask::Call(at, name, ..) if *at == row && name == "save")),
            "{found:?}"
        );
    }
}
