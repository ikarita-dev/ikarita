use super::Kind;
use crate::parse::PhpParser;

#[test]
fn each_method_has_its_own_names() {
    let code = "<?php\nnamespace App;\nuse App\\Orders;\nuse App\\Old;\nclass A {\n private ?Orders $orders;\n use Pays;\n function __construct(private Mail $mail, Old $old) {\n  $this->old = $old;\n }\n function Show() {\n  $this->orders->all(); self::check(); new Old(); help();\n  if ($x) { $this->viewBuilder()->setLayout('print'); }\n }\n function raw() { $this->viewBuilder()->disableAutoLayout(); }\n}\n";
    let file = PhpParser::new().expect("a parser").code(code);
    let inside = &file.inside;
    let has = |name: &str, kind: Kind, value: &str| {
        let member = inside.members.iter().find(|m| m.name == name);
        member.is_some_and(|m| m.names.contains(&(kind, value.to_owned())))
    };
    assert!(has("", Kind::Type, "App\\Pays") && inside.traits == ["App\\Pays"]);
    assert!(!has("", Kind::Class, "App\\Old"));
    assert!(has("show", Kind::Class, "App\\Old"));
    assert!(has("show", Kind::Member, "orders") && has("show", Kind::Member, "check"));
    assert!(has("show", Kind::Function, "app\\help"));
    assert!(has("show", Kind::MaybeLayout, "print"));
    assert!(has("raw", Kind::Layout, ""));
    let holds: Vec<String> = inside
        .holds
        .iter()
        .map(|(name, class)| format!("{name} {class}"))
        .collect();
    assert!(has("show", Kind::Call, "$orders>all") && has("show", Kind::Class, "App\\Old"));
    assert_eq!(
        holds,
        ["orders App\\Orders", "mail App\\Mail", "old App\\Old"]
    );
    assert_eq!(inside.at(12).map(|m| m.name.as_str()), Some("show"));
    assert_eq!(inside.at(6).map(|m| m.name.as_str()), Some(""));
}

#[test]
fn a_call_has_the_object_that_it_is_of() {
    let code = "<?php\nnamespace App;\nclass A {\n function pay(Card $card, $other): ?Bill {\n  $card->Check(); $other->no(); $card->find('open');\n  $bill = new Bill(); $bill->send();\n  $mail = $this->mail; $mail->write();\n  $this->next()->go(); (new Old)->run(); Box::open(); resolve(Shop::class)->sell();\n  $bill = $other; $bill->lost();\n }\n function last() { $card->no(); }\n}\n";
    let file = PhpParser::new().expect("a parser").code(code);
    let calls = |name: &str| -> Vec<&str> {
        let mut members = file.inside.members.iter();
        let member = members.find(|m| m.name == name).expect("the method");
        let calls = member.names.iter().filter(|(kind, _)| *kind == Kind::Call);
        calls.map(|(_, call)| call.as_str()).collect()
    };
    assert_eq!(
        calls("pay"),
        [
            "App\\Card>check",
            "App\\Card>findopen",
            "App\\Card>find",
            "App\\Bill>send",
            "$mail>write",
            "()next>go",
            "App\\Old>run",
            "App\\Box>open",
            "App\\Shop>sell"
        ]
    );
    assert!(calls("last").is_empty());
    assert_eq!(
        file.inside.returns,
        [("pay".to_owned(), "App\\Bill".to_owned())]
    );
    let code = "<?php\nnamespace App;\nclass A extends B implements Pays, \\Countable {}\n";
    let file = PhpParser::new().expect("a parser").code(code);
    assert_eq!(file.inside.implements, ["App\\Pays", "Countable"]);
}
