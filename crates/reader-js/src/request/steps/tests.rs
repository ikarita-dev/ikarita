use std::collections::BTreeSet;

use ikarita_model::{Facts, Stop};

use crate::support::facts;

const NEXT: (&str, &str) = (
    "package.json",
    r#"{"name":"shop","dependencies":{"next":"16.0.0"}}"#,
);

/// The functions that the code from `start` runs, what it asks and its gaps:
/// the same walk as the way of an address in the core.
fn from(facts: &Facts, start: &Stop) -> Vec<String> {
    let name = |stop: &Stop| {
        let own = facts.functions.iter().find(|own| own.at == *stop);
        own.map(|own| own.name.clone())
    };
    let mut seen: BTreeSet<(&Stop, bool)> = BTreeSet::from([(start, true)]);
    let mut front = vec![(start, true)];
    while let Some((at, sure)) = front.pop() {
        for step in facts.steps.iter().filter(|own| own.from == *at) {
            let is_group = at.is_whole() && !step.to.is_whole();
            if !is_group && seen.insert((&step.to, sure && step.sure)) {
                front.push((&step.to, sure && step.sure));
            }
        }
    }
    let word = |sure: bool| if sure { "" } else { "perhaps " };
    let is_sure = |stop: &Stop| seen.contains(&(stop, true));
    let stops: BTreeSet<&Stop> = seen.iter().map(|(stop, _)| *stop).collect();
    let mut found = BTreeSet::new();
    for stop in stops.iter().copied() {
        if let Some(name) = name(stop) {
            found.insert(format!("{}{name}", word(is_sure(stop))));
        }
        for own in facts.asks.iter().filter(|own| own.from == *stop) {
            let to = name(&own.to).or_else(|| own.to.member.clone());
            let library = own.through.as_ref().map(|own| own.replace("{}.", ""));
            found.insert(format!(
                "asks {}{}{}",
                word(own.sure && is_sure(stop)),
                library.unwrap_or_default(),
                to.unwrap_or_default()
            ));
        }
        for own in facts.gaps.iter().filter(|own| own.from == *stop) {
            found.insert(format!("gap: {}", own.text));
        }
    }
    found.into_iter().collect()
}

fn way(files: &[(&str, &str)], label: &str) -> Vec<String> {
    let mut all = files.to_vec();
    all.push(NEXT);
    let facts = facts(&all);
    let start = facts.starts.iter().find(|own| own.label == label);
    let start = start.expect("the address").to.clone().expect("its stop");
    from(&facts, &start)
}

const MAIL: (&str, &str) = (
    "lib/mail.ts",
    "export const sendLink = async () => fetch('https://mail.example');\nexport const sendReset = async () => 1;\n",
);

const BETTER: (&str, &str) = (
    "lib/auth.ts",
    r#"import { betterAuth } from "better-auth";
import { magicLink } from "better-auth/plugins";
import { sendLink, sendReset } from "./mail";
export const auth = betterAuth({
  emailAndPassword: { sendResetPassword: async () => { await sendReset(); } },
  plugins: [magicLink({ sendMagicLink: async () => { await sendLink(); } })],
});
"#,
);

#[test]
fn a_call_that_asks_for_the_session_never_reaches_the_options() {
    let page = "import { auth } from \"../lib/auth\";\nexport default async function Home() { return await auth.api.getSession({}); }\n";
    let way = way(&[MAIL, BETTER, ("app/page.tsx", page)], "/");
    assert_eq!(way, ["Home"]);
}

#[test]
fn a_call_that_starts_a_sign_in_runs_perhaps_the_option_with_its_name() {
    let action = "\"use server\";\nimport { auth } from \"../lib/auth\";\nexport async function sendIt() { await auth.api.signInMagicLink({}); }\n";
    let page = "import { sendIt } from \"./actions\";\nexport default function Home() { return <form action={sendIt} />; }\n";
    let files = [
        MAIL,
        BETTER,
        ("app/actions.ts", action),
        ("app/page.tsx", page),
    ];
    assert_eq!(way(&files, "/"), ["Home", "asks sendIt"]);
    let mut all = files.to_vec();
    all.push(NEXT);
    let facts = facts(&all);
    let of = |name: &str| {
        let own = facts.functions.iter().find(|own| own.name == name);
        from(&facts, &own.expect("a function").at)
    };
    assert_eq!(
        of("sendIt"),
        ["asks perhaps Better Auth then runs sendMagicLink", "sendIt"]
    );
    assert_eq!(of("sendMagicLink"), ["sendLink", "sendMagicLink"]);
}

#[test]
fn the_client_of_the_library_and_its_address_reach_the_options_too() {
    let client = "import { createAuthClient } from \"better-auth/react\";\nexport const authClient = createAuthClient();\n";
    let page = "\"use client\";\nimport { authClient } from \"../lib/client\";\nexport default function Home() { return <a onClick={() => authClient.signIn.magicLink({})} />; }\n";
    let other = "\"use client\";\nimport { authClient } from \"../../lib/client\";\nexport default function Me() { return authClient.useSession(); }\n";
    let route = "import { auth } from \"../../../../lib/auth\";\nimport { toNextJsHandler } from \"better-auth/next-js\";\nexport const { GET, POST } = toNextJsHandler(auth);\n";
    let files = [
        MAIL,
        BETTER,
        ("lib/client.ts", client),
        ("app/page.tsx", page),
        ("app/me/page.tsx", other),
        ("app/api/auth/[...all]/route.ts", route),
    ];
    let home = way(&files, "/");
    assert!(home.contains(&"asks perhaps Better Auth then runs sendMagicLink".to_owned()));
    assert!(!home.iter().any(|own| own.contains("sendResetPassword")));
    let me = way(&files, "/me");
    assert!(!me.iter().any(|own| own.starts_with("asks")), "{me:?}");
    let answer = way(&files, "POST /api/auth/[...all]");
    let asks: Vec<&String> = answer
        .iter()
        .filter(|own| own.starts_with("asks"))
        .collect();
    assert_eq!(
        asks,
        [
            "asks perhaps Better Auth then runs sendMagicLink",
            "asks perhaps Better Auth then runs sendResetPassword"
        ]
    );
}

#[test]
fn next_auth_runs_the_function_of_the_provider() {
    let auth = r#"import NextAuth from "next-auth";
import EmailProvider from "next-auth/providers/email";
import { sendLink, sendReset } from "./mail";
export const options = {
  providers: [EmailProvider({ sendVerificationRequest: async () => { await sendLink(); } })],
  callbacks: { signIn: async () => true, session: async () => sendReset() },
};
export default NextAuth(options);
"#;
    let page = "\"use client\";\nimport { signIn } from \"next-auth/react\";\nexport default function Home() { return <a onClick={() => signIn(\"email\")} />; }\n";
    let route = "import handler from \"../../../../lib/auth\";\nexport { handler as GET, handler as POST };\n";
    let files = [
        MAIL,
        ("lib/auth.ts", auth),
        ("app/page.tsx", page),
        ("app/api/auth/[...nextauth]/route.ts", route),
    ];
    // `signIn` of this app uses no code: the card has nothing to say of it.
    assert_eq!(
        way(&files, "/"),
        [
            "Home",
            "asks perhaps NextAuth then runs sendVerificationRequest"
        ]
    );
}

#[test]
fn an_object_of_functions_runs_only_the_one_that_the_code_names() {
    let data = "export const users = {\n  find: async () => one(),\n  remove: async () => two(),\n};\nfunction one() { return 1; }\nfunction two() { return 2; }\n";
    let page = "import { users } from \"../lib/users\";\nexport default async function Home() { return await users.find(); }\n";
    let files = [("lib/users.ts", data), ("app/page.tsx", page)];
    assert_eq!(way(&files, "/"), ["Home", "find", "one"]);
}

#[test]
fn a_module_that_the_code_loads_gives_the_names_that_it_takes() {
    let page = "export default async function Home() {\n  const { sendLink } = await import(\"../lib/mail\");\n  const own = await import(\"../lib/mail\").then((all) => all.sendReset);\n  return sendLink(own);\n}\n";
    let files = [MAIL, ("app/page.tsx", page)];
    assert_eq!(way(&files, "/"), ["Home", "sendLink", "sendReset"]);
}

#[test]
fn a_way_with_a_gap_says_it() {
    let half =
        "export function good() { return 1; }\nexport function bad() { return prisma.(x; }\n";
    let page = "\"use client\";\nimport { bad, good } from \"../lib/half\";\nexport default function Home() { good(); bad(); return fetch(\"/api/none\"); }\n";
    let files = [("lib/half.ts", half), ("app/page.tsx", page)];
    let way = way(&files, "/");
    assert!(way.contains(&"good".to_owned()), "{way:?}");
    let gaps: Vec<&String> = way.iter().filter(|own| own.starts_with("gap")).collect();
    assert_eq!(
        gaps,
        [
            "gap: It asks an address that the map cannot tell.",
            "gap: The map cannot read a part of half.ts, and this code uses it."
        ]
    );
}

#[test]
fn a_page_asks_the_address_with_its_method() {
    let route =
        "export async function GET() { return 1; }\nexport async function POST() { return 2; }\n";
    let page = "\"use client\";\nexport default function Home() { return fetch(\"/api/orders\", { method: \"POST\" }); }\n";
    let files = [("app/api/orders/route.ts", route), ("app/page.tsx", page)];
    let way = way(&files, "/");
    assert_eq!(way, ["Home", "asks POST /api/orders"]);
}

#[test]
fn an_address_in_a_variable_is_a_gap_and_a_client_of_the_app_perhaps_asks() {
    let route = "export async function POST() { return 2; }\n";
    let client = "export const send = (path: string, own: object) => fetch(path, own);\nexport const ask = <T,>(path: string) => other(path);\nfunction other(path: string) { return path; }\n";
    let page = "\"use client\";\nimport { ask } from \"../lib/client\";\nexport default function Home({ way }) {\n  ask<void>(\"/api/orders\");\n  const end = way ? { url: way } : { url: \"/x\" };\n  return fetch(end.url);\n}\n";
    let files = [
        ("app/api/orders/route.ts", route),
        ("lib/client.ts", client),
        ("app/page.tsx", page),
    ];
    assert_eq!(
        way(&files, "/"),
        [
            "Home",
            "ask",
            "asks perhaps POST /api/orders",
            "gap: It asks an address that the map cannot tell.",
            "other"
        ]
    );
}

#[test]
fn a_query_in_a_text_is_open_only_when_it_asks_a_table() {
    let lib = "import { sql } from \"drizzle-orm\";\nexport const lock = (db: Db) => db.execute(sql`select pg_advisory_xact_lock(1)`);\nexport const all = (db: Db) => db.execute(sql`select id from orders`);\n";
    let page = "import { all, lock } from \"../lib/data\";\nexport default function Home() { return [all, lock]; }\n";
    let facts = facts(&[NEXT, ("lib/data.ts", lib), ("app/page.tsx", page)]);
    let lines: BTreeSet<Option<u32>> = facts
        .open_queries
        .iter()
        .map(|own| own.place.line)
        .collect();
    assert_eq!(lines, BTreeSet::from([Some(3)]));
}

mod tables;

/// The page asks a route whose body the parser cannot read: the way names
/// the route, and says the gap.
#[test]
fn a_route_with_a_body_that_cannot_be_read_is_a_gap() {
    let route = "export async function GET() { return prisma.(x; }\n";
    let page =
        "\"use client\";\nexport default function Home() { return fetch(\"/api/orders\"); }\n";
    let files = [("app/api/orders/route.ts", route), ("app/page.tsx", page)];
    assert_eq!(way(&files, "/"), ["Home", "asks GET /api/orders"]);
    let gap = "gap: The map cannot read a part of route.ts, and this code uses it.";
    assert_eq!(way(&files, "GET /api/orders"), [gap]);
}
