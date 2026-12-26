use crate::support::facts;

const LOGIN: &str = "import { betterAuth } from \"better-auth\";\nimport { sendLink } from \"./email\";\nexport const auth = betterAuth({ send: sendLink });\n";

fn counts(name: &str, email: &str) -> Vec<(String, usize)> {
    let files = [
        (
            "package.json",
            r#"{"name":"shop","dependencies":{"next":"16.0.0"}}"#,
        ),
        (
            "app/page.tsx",
            "import \"../lib/auth\";\nexport default function Page() {}\n",
        ),
        ("lib/auth.ts", LOGIN),
        ("lib/email.ts", email),
        ("lib/transport.ts", "export function send() {}\n"),
        ("lib/text.ts", "export const title = () => 1;\n"),
    ];
    let facts = facts(name, &files);
    let own = facts.functions_to.into_iter();
    own.filter(|own| own.from == "lib/email.ts")
        .map(|own| (own.to, own.count))
        .collect()
}

#[test]
fn only_the_exported_functions_that_reach_the_file_count() {
    let email = "import { send } from \"./transport\";\nimport { title } from \"./text\";\nfunction deliver() { send(); }\nexport async function sendLink() { deliver(); }\nexport const sendBill = () => send(title());\nexport function subject() { return 1; }\nconst sendNote = () => send();\nexport { sendNote as note };\n";
    assert_eq!(
        counts("count", email),
        [
            ("lib/text.ts".to_owned(), 1),
            ("lib/transport.ts".to_owned(), 3)
        ]
    );
}

#[test]
fn a_count_that_is_not_certain_is_not_there() {
    let object = "import { send } from \"./transport\";\nexport const mail = { link: () => send() };\nexport function sendLink() { send(); }\n";
    assert_eq!(counts("object", object), []);
    let passes = "import { send } from \"./transport\";\nexport * from \"./transport\";\nexport function sendLink() { send(); }\n";
    assert_eq!(counts("passes", passes), []);
}
