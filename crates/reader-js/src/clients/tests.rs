use ikarita_model::GapKind;

use super::is_unseen;
use crate::support::facts;

/// The packages that the way names, for the code of one file of the server.
fn packages(code: &str) -> Vec<String> {
    let manifest = r#"{"name":"shop","dependencies":{"next":"16.0.0","@axiomhq/js":"1","@upstash/redis":"1","@vercel/edge-config":"1","zod":"3","slack-notify":"1","stripe":"1","@t3-oss/env-nextjs":"1"}}"#;
    let facts = facts(&[
        ("package.json", manifest),
        (
            "app/api/a/route.ts",
            "import { run } from \"../../../lib/a\";\nexport const GET = () => run();\n",
        ),
        ("lib/a.ts", code),
    ]);
    let all = facts.gaps.iter().filter(|own| own.kind == GapKind::Package);
    all.map(|own| own.text.clone()).collect()
}

fn with(import: &str, call: &str) -> Vec<String> {
    packages(&format!(
        "{import}\nconst own = {call};\nexport const run = () => own;\n"
    ))
}

#[test]
fn a_package_with_a_key_or_an_address_is_a_client() {
    let axiom = "import { Axiom } from \"@axiomhq/js\";";
    for call in [
        "new Axiom({ token: process.env.AXIOM_TOKEN })",
        "new Axiom({ token })",
        "new Axiom(env.axiom.token)",
    ] {
        assert_eq!(with(axiom, call), ["@axiomhq/js"], "{call}");
    }
    // The value is not in the data.
    let slack = "import notify from \"slack-notify\";";
    assert_eq!(with(slack, "notify(process.env.HOOK!)"), ["slack-notify"]);
    let redis = "import { Redis } from \"@upstash/redis\";";
    assert_eq!(with(redis, "Redis.fromEnv()"), ["@upstash/redis"]);
    let edge = "import { get } from \"@vercel/edge-config\";";
    assert_eq!(with(edge, "get(\"flags\")"), ["@vercel/edge-config"]);
}

#[test]
fn a_package_that_only_works_in_the_app_is_not_named() {
    let zod = "import { z } from \"zod\";";
    for call in [
        "z.object({ url: z.string(), token: z.string() })",
        "z.string().default(process.env.URL)",
    ] {
        assert!(with(zod, call).is_empty(), "{call}");
    }
    // It only passes the variables on.
    let env = "import { createEnv } from \"@t3-oss/env-nextjs\";";
    let call = "createEnv({ runtimeEnv: { KEY: process.env.KEY } })";
    assert!(with(env, call).is_empty());
    // A type, the code of the browser, a module of Node.js.
    let is_type = "import type { Axiom } from \"@axiomhq/js\";";
    assert!(with(is_type, "make({ token: process.env.KEY })").is_empty());
    let browser = "\"use client\";\nimport { Axiom } from \"@axiomhq/js\";";
    assert!(with(browser, "new Axiom({ token })").is_empty());
    let node = "import { createHmac } from \"crypto\";";
    assert!(with(node, "createHmac(\"sha256\", process.env.KEY)").is_empty());
}

#[test]
fn a_package_whose_work_the_card_shows_is_not_named() {
    for module in [
        "stripe",
        "@prisma/client",
        "postgres",
        "drizzle-orm/node-postgres",
        "@planetscale/database",
        "next-auth/jwt",
        "next/server",
    ] {
        assert!(!is_unseen(module), "{module}");
    }
    // The map knows the store, and the card names nothing of it.
    assert!(is_unseen("@upstash/redis"));
}
