use ikarita_model::{Place, Text};

use crate::composer::Composer;
use crate::parse::{Doc, PhpFile};
use crate::paths::file_name;

/// The names and the descriptions that `composer create-project` copies from
/// a framework skeleton: they say nothing about the app (31a, D555).
const SKELETONS: [&str; 5] = [
    "laravel/laravel",
    "symfony/skeleton",
    "symfony/website-skeleton",
    "cakephp/app",
    "slim/slim-skeleton",
];
const SKELETON_TEXTS: [&str; 5] = [
    "The skeleton application for the Laravel framework.",
    "The Laravel Framework.",
    "A minimal Symfony project recommended to create bare bones applications",
    "CakePHP skeleton app",
    "A Slim Framework skeleton application for rapid development",
];

/// The name of the App in its `composer.json`, when it is its own.
pub(crate) fn own_name(composer: &Composer) -> Option<&str> {
    composer
        .name
        .as_deref()
        .filter(|name| !name.is_empty() && !SKELETONS.contains(name))
}

/// The `description` of a `composer.json`, when it is its own.
pub(crate) fn of_manifest(composer: &Composer) -> Option<Text> {
    let (text, line) = composer.description.as_ref()?;
    (!SKELETON_TEXTS.contains(&text.trim())).then(|| Text {
        text: text.clone(),
        place: Place::line(&composer.path, *line),
        last_line: *line,
    })
}

/// The description of a code file (31b, D562): the PHPDoc block of the
/// declaration with the name of the file, else of the first declaration,
/// else of the file.
pub(crate) fn of_file(path: &str, file: &PhpFile) -> Option<Text> {
    let stem = file_name(path).split('.').next().unwrap_or_default();
    let own = file
        .decls
        .iter()
        .find(|decl| decl.name.rsplit('\\').next() == Some(stem));
    let doc = own
        .and_then(|decl| decl.doc.as_ref())
        .or_else(|| file.decls.first().and_then(|decl| decl.doc.as_ref()))
        .or(file.doc.as_ref())?;
    Some(text(path, doc))
}

fn text(path: &str, doc: &Doc) -> Text {
    Text {
        text: doc.text.clone(),
        place: Place::line(path, doc.first_line),
        last_line: doc.last_line,
    }
}

#[cfg(test)]
mod tests {
    use super::{of_file, of_manifest, own_name};
    use crate::composer::Composer;
    use crate::parse::PhpParser;

    fn description(path: &str, source: &str) -> Option<String> {
        let file = PhpParser::new().expect("a parser").code(source);
        of_file(path, &file).map(|text| text.text)
    }

    #[test]
    fn the_class_with_the_name_of_the_file_wins() {
        let two =
            "<?php\n/** A line of an order. */\nclass Line {}\n/** One order. */\nclass Order {}\n";
        assert_eq!(
            description("app/Order.php", two).as_deref(),
            Some("One order.")
        );
        assert_eq!(
            description("app/orders.php", two).as_deref(),
            Some("A line of an order.")
        );
        let helpers = "<?php\n/** Formats prices. */\n\nfunction price() {}\n";
        assert_eq!(
            description("app/helpers.php", helpers).as_deref(),
            Some("Formats prices.")
        );
    }

    #[test]
    fn the_texts_of_a_skeleton_are_not_the_app() {
        let read = |text: &str| Composer::read("composer.json", text.as_bytes()).expect("a file");
        let laravel = read(
            r#"{"name": "laravel/laravel", "description": "The skeleton application for the Laravel framework."}"#,
        );
        assert_eq!(own_name(&laravel), None);
        assert_eq!(of_manifest(&laravel), None);
        let cake = read(r#"{"name": "cakephp/app", "description": "CakePHP skeleton app"}"#);
        assert_eq!((own_name(&cake), of_manifest(&cake)), (None, None));
        let shop = read(r#"{"name": "acme/shop", "description": "Sells tea."}"#);
        assert_eq!(own_name(&shop), Some("acme/shop"));
        assert_eq!(
            of_manifest(&shop).map(|text| text.text).as_deref(),
            Some("Sells tea.")
        );
    }
}
