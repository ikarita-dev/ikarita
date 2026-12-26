use crate::support::facts;

const PACKAGE: (&str, &str) = (
    "package.json",
    r#"{"name":"shop","dependencies":{"next":"16.0.0"}}"#,
);

fn found(files: &[(&str, &str)]) -> Vec<String> {
    // Each file has a page that uses it, so the reader keeps it.
    let page: String = files
        .iter()
        .filter_map(|(path, _)| path.strip_suffix(".ts"))
        .map(|path| format!("import \"../{path}\";\n"))
        .collect();
    let page = page + "export default function Page() {}\n";
    let mut files = files.to_vec();
    files.push(("app/page.tsx", &page));
    let facts = facts(&files);
    let places = facts.sign_ins.iter();
    places
        .map(|own| format!("{}:{}", own.path, own.line.unwrap_or(0)))
        .collect()
}

#[test]
fn a_file_that_calls_a_sign_in_library_or_writes_its_options() {
    let files = [
        PACKAGE,
        (
            "lib/login.ts",
            "import { betterAuth as make } from \"better-auth\";\n\nexport const auth = make({});\n",
        ),
        (
            "lib/options.ts",
            "import { type NextAuthOptions } from \"next-auth\";\nexport const options: NextAuthOptions = {};\n",
        ),
        (
            "lib/config.ts",
            "import type { NextAuthConfig } from \"next-auth\";\nexport const config = {} satisfies NextAuthConfig;\n",
        ),
        (
            "lib/zero.ts",
            "import { Auth0Client } from \"@auth0/nextjs-auth0/server\";\nexport const auth0 = new Auth0Client();\n",
        ),
        (
            "proxy.ts",
            "import { clerkMiddleware } from \"@clerk/nextjs/server\";\nexport default clerkMiddleware();\n",
        ),
    ];
    assert_eq!(
        found(&files),
        [
            "lib/config.ts:2",
            "lib/login.ts:3",
            "lib/options.ts:2",
            "lib/zero.ts:2",
            "proxy.ts:2"
        ]
    );
}

#[test]
fn a_file_that_asks_for_the_session_or_only_names_a_type_sets_up_nothing() {
    let files = [
        PACKAGE,
        (
            "lib/session.ts",
            "import { getServerSession, NextAuthOptions } from \"next-auth\";\n// betterAuth({})\nexport const user = (options: NextAuthOptions) => getServerSession(options);\n",
        ),
        (
            "lib/icons.ts",
            "import { NextAuth } from \"./next-auth\";\nexport const icon = NextAuth();\n",
        ),
        ("lib/next-auth.ts", "export const NextAuth = () => 1;\n"),
    ];
    assert_eq!(found(&files), [""; 0]);
}

#[test]
fn a_function_of_a_package_of_the_repository_sets_it_up_too() {
    let files = [
        (
            "package.json",
            r#"{"name":"shop","dependencies":{"next":"16.0.0"},"workspaces":["packages/*"]}"#,
        ),
        (
            "packages/login/package.json",
            r#"{"name":"@shop/login","exports":{".":"./src/index.ts"}}"#,
        ),
        (
            "packages/login/src/index.ts",
            "export { createLogin, ready } from \"./login\";\n",
        ),
        (
            "packages/login/src/login.ts",
            "import { betterAuth } from \"better-auth\";\nexport function createLogin() {\n  return betterAuth({});\n}\nexport const ready = betterAuth({});\n",
        ),
        (
            "lib/auth.ts",
            "import { createLogin } from \"@shop/login\";\n\nexport const auth = createLogin();\n",
        ),
        // The value is ready: this file only uses it.
        (
            "lib/user.ts",
            "import { ready } from \"@shop/login\";\nexport const user = () => ready.user();\n",
        ),
    ];
    assert_eq!(
        found(&files),
        ["lib/auth.ts:3", "packages/login/src/login.ts:3"]
    );
}
