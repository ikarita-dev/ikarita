use super::{Pinned, read};

const TEXT: &str = r#"# Pin npm packages by running ./bin/importmap

pin "application"
pin "@hotwired/turbo-rails", to: "turbo.min.js"
pin "lodash", to: "https://cdn.jsdelivr.net/npm/lodash@4.17.21/lodash.js"
pin "@twilio/voice-sdk" # @2.12.1
pin_all_from "app/javascript/controllers", under: "controllers"
pin_all_from "app/javascript/lib"
pin "maps/loader", to: "maps/loader.js", preload: false
"#;

fn exists(path: &str) -> bool {
    [
        "web/app/javascript/application.js",
        "web/app/javascript/controllers/index.js",
        "web/app/javascript/controllers/hello_controller.js",
        "web/app/javascript/lib/format.js",
        "web/app/javascript/maps/loader.js",
    ]
    .iter()
    .any(|known| *known == path || *known == format!("{path}.js"))
}

#[test]
fn the_pins_and_the_folders_of_a_file() {
    let map = read(TEXT);
    let names: Vec<(&str, &str, u32)> = map
        .pins
        .iter()
        .map(|pin| (pin.name.as_str(), pin.to.as_str(), pin.line))
        .collect();
    assert_eq!(
        names,
        [
            ("application", "application.js", 3),
            ("@hotwired/turbo-rails", "turbo.min.js", 4),
            (
                "lodash",
                "https://cdn.jsdelivr.net/npm/lodash@4.17.21/lodash.js",
                5
            ),
            ("@twilio/voice-sdk", "@twilio/voice-sdk.js", 6),
            ("maps/loader", "maps/loader.js", 9),
        ]
    );
    assert_eq!(map.pins[3].version.as_deref(), Some("2.12.1"));
    assert_eq!(
        map.all,
        [
            (
                "app/javascript/controllers".to_owned(),
                Some("controllers".to_owned())
            ),
            ("app/javascript/lib".to_owned(), None),
        ]
    );
}

#[test]
fn a_name_finds_its_file_or_is_a_package() {
    let map = read(TEXT);
    let find = |name: &str| map.find("web", name, &exists);
    let path = |p: &str| Some(Pinned::Path(p.to_owned()));
    assert_eq!(
        find("application"),
        path("web/app/javascript/application.js")
    );
    assert_eq!(
        find("controllers"),
        path("web/app/javascript/controllers/index")
    );
    assert_eq!(
        find("controllers/hello_controller"),
        path("web/app/javascript/controllers/hello_controller")
    );
    assert_eq!(find("format"), path("web/app/javascript/lib/format"));
    assert_eq!(
        find("maps/loader"),
        path("web/app/javascript/maps/loader.js")
    );
    assert_eq!(find("@hotwired/turbo-rails"), Some(Pinned::Package));
    assert_eq!(find("lodash"), Some(Pinned::Package));
    assert_eq!(find("@twilio/voice-sdk"), Some(Pinned::Package));
    assert_eq!(find("react"), None);
}

#[test]
fn the_import_map_of_symfony() {
    let map = super::read_php(
        "<?php\n\n/**\n * 'no' => ['path' => './no.js'],\n */\nreturn [\n    'app' => [\n        'path' => './assets/app.js',\n        'entrypoint' => true,\n    ],\n    'cart' => ['path' => './assets/cart/index.js'],\n    '@hotwired/turbo' => ['version' => '8.0.4'],\n    'bootstrap/dist/css/bootstrap.min.css' => [\n        'version' => '5.3.3',\n        'type' => 'css',\n    ],\n];\n",
    );
    let pins: Vec<(&str, &str, Option<&str>, u32)> = map
        .pins
        .iter()
        .map(|pin| {
            (
                pin.name.as_str(),
                pin.to.as_str(),
                pin.version.as_deref(),
                pin.line,
            )
        })
        .collect();
    assert_eq!(
        pins,
        [
            ("app", "./assets/app.js", None, 7),
            ("cart", "./assets/cart/index.js", None, 11),
            ("@hotwired/turbo", "", Some("8.0.4"), 12),
            (
                "bootstrap/dist/css/bootstrap.min.css",
                "",
                Some("5.3.3"),
                13
            ),
        ]
    );
    let exists = |path: &str| path == "web/assets/cart/index.js";
    assert_eq!(
        map.find("web", "cart", &exists),
        Some(Pinned::Path("web/assets/cart/index.js".to_owned()))
    );
    assert_eq!(
        map.find("web", "@hotwired/turbo", &exists),
        Some(Pinned::Package)
    );
}
