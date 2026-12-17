use ikarita_model::LeftOutReason as R;

use super::{Place, by_path};

fn app(base: &str) -> Place<'_> {
    Place {
        base,
        website: false,
        configuration: false,
    }
}

fn reason(path: &str, base: &str) -> Option<R> {
    let configuration = crate::paths::folder_of(path) == base;
    by_path(
        path,
        Place {
            configuration,
            ..app(base)
        },
    )
}

#[test]
fn the_example_js_left_out() {
    let cases = [
        ("src/main.ts", None),
        ("src/routes.gen.ts", Some(R::Generated)),
        ("scripts/plan.ts", Some(R::Scripts)),
        ("src/db/migrations/001.ts", Some(R::Scripts)),
        ("src/scripts/menu.ts", None),
        ("src/build/plan.ts", None),
        ("src/main.test.ts", Some(R::Tests)),
        ("test/a.ts", Some(R::Tests)),
        ("e2e/b.ts", Some(R::Tests)),
        ("e2e-smoke/b.ts", Some(R::Tests)),
        ("src/Button.stories.tsx", Some(R::Stories)),
        ("src/types.d.ts", Some(R::Types)),
        ("src/old.min.js", Some(R::Minified)),
        ("build/main.js", Some(R::Built)),
        ("dist/main.js", Some(R::Built)),
        ("vite.config.ts", Some(R::Configuration)),
        ("src/vite.config.ts", None),
        ("vendor/lib.js", Some(R::ThirdParty)),
        ("Gruntfile.js", Some(R::Configuration)),
        ("src/.cache/a.js", Some(R::ThirdParty)),
    ];
    for (path, expected) in cases {
        assert_eq!(reason(path, "."), expected, "{path}");
    }
}

#[test]
fn the_rules_of_build_out_and_scripts_count_from_the_app_folder() {
    assert_eq!(reason("web/build/a.ts", "web"), Some(R::Built));
    assert_eq!(reason("web/src/out/a.ts", "web"), None);
    assert_eq!(reason("web/app/scripts/a.ts", "web"), None);
    assert_eq!(reason("web/lib/scripts/a.ts", "web"), Some(R::Scripts));
    let website = Place {
        website: true,
        ..app("site")
    };
    assert_eq!(by_path("site/scripts/theme.js", website), None);
    assert_eq!(reason("web/Tests/a.ts", "web"), Some(R::Tests));
}
