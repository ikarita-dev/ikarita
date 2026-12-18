use crate::apps::find;
use crate::resolve::{Resolver, Target};
use crate::support::{bytes, repo};
use crate::tsconfig::Configs;

/// The targets of module names, from a file of the repository.
fn targets(
    files: &'static [(&'static str, &'static str)],
    from: &str,
    names: &[&str],
) -> Vec<Target> {
    let repo = repo(files);
    let bytes = bytes(files);
    let apps = find(&repo);
    let mut configs = Configs::new(&repo, &bytes);
    let left = |_: &str| false;
    let mut resolver = Resolver::new(&repo, &apps, &mut configs, &left);
    names
        .iter()
        .map(|name| resolver.resolve(from, name))
        .collect()
}

fn file(path: &str) -> Target {
    Target::File(path.to_owned())
}

const NUXT: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{ "dependencies": { "nuxt": "^4.1.0" } }"#,
    ),
    ("tsconfig.json", r#"{ "extends": "./.nuxt/tsconfig.json" }"#),
    ("app/app.vue", ""),
    ("app/pages/index.vue", ""),
    ("app/components/OrderLines.vue", ""),
    ("shared/money.ts", ""),
];

#[test]
fn the_aliases_of_nuxt() {
    let names = [
        "~/components/OrderLines.vue",
        "@/components/OrderLines",
        "~~/shared/money",
        "@@/shared/money.ts",
        "#imports",
        "#build/x",
        "~/gone",
    ];
    assert_eq!(
        targets(NUXT, "app/pages/index.vue", &names),
        [
            file("app/components/OrderLines.vue"),
            file("app/components/OrderLines.vue"),
            file("shared/money.ts"),
            file("shared/money.ts"),
            Target::Nothing,
            Target::Nothing,
            Target::NotHeld,
        ]
    );
}

const KIT: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{ "devDependencies": { "@sveltejs/kit": "2", "svelte": "5" } }"#,
    ),
    ("vite.config.ts", ""),
    ("src/routes/+page.svelte", ""),
    ("src/lib/index.ts", ""),
    ("src/lib/Counter.svelte", ""),
];

#[test]
fn the_aliases_of_sveltekit() {
    let names = [
        "$lib",
        "$lib/Counter.svelte",
        "$app/navigation",
        "$env/static/public",
        "$service-worker",
    ];
    assert_eq!(
        targets(KIT, "src/routes/+page.svelte", &names),
        [
            file("src/lib/index.ts"),
            file("src/lib/Counter.svelte"),
            Target::Nothing,
            Target::Nothing,
            Target::Nothing,
        ]
    );
}

const VUE_CLI: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{ "dependencies": { "vue": "2" }, "devDependencies": { "@vue/cli-service": "5" } }"#,
    ),
    ("src/main.js", ""),
    ("src/components/Cart.vue", ""),
    ("src/components/menu/index.vue", ""),
];

#[test]
fn vue_cli_at_and_the_vue_tries_with_no_extension() {
    let names = [
        "@/components/Cart",
        "./components/Cart",
        "./components/menu",
        "@/components/menu",
    ];
    assert_eq!(
        targets(VUE_CLI, "src/main.js", &names),
        [
            file("src/components/Cart.vue"),
            file("src/components/Cart.vue"),
            file("src/components/menu/index.vue"),
            file("src/components/menu/index.vue"),
        ]
    );
}

const LARAVEL: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{ "devDependencies": { "laravel-vite-plugin": "1", "vue": "3", "vite": "6" } }"#,
    ),
    ("vite.config.js", ""),
    ("resources/js/app.js", ""),
    ("resources/js/Layouts/Main.vue", ""),
];

#[test]
fn laravel_at_goes_to_resources_js() {
    assert_eq!(
        targets(LARAVEL, "resources/js/app.js", &["@/Layouts/Main.vue"]),
        [file("resources/js/Layouts/Main.vue")]
    );
}

const PATHS_FIRST: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{ "dependencies": { "nuxt": "^2.17.3" } }"#,
    ),
    (
        "tsconfig.json",
        r#"{ "compilerOptions": { "paths": { "~/*": ["./web/*"] } } }"#,
    ),
    ("pages/index.vue", ""),
    ("components/A.vue", ""),
    ("web/components/A.vue", ""),
];

#[test]
fn paths_of_tsconfig_come_before_an_alias() {
    assert_eq!(
        targets(
            PATHS_FIRST,
            "pages/index.vue",
            &["~/components/A", "~/components/B"]
        ),
        [file("web/components/A.vue"), Target::NotHeld]
    );
}
