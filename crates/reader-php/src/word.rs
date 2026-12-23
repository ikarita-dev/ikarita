use ikarita_model::Output;

use crate::apps::{Apps, Source};

/// The packages whose name is a tag, as written (31a).
const TAGS: [&str; 20] = [
    "laravel/framework",
    "livewire/livewire",
    "inertiajs/inertia-laravel",
    "filament/filament",
    "laravel/horizon",
    "laravel/octane",
    "laravel/sanctum",
    "laravel/passport",
    "laravel/mcp",
    "symfony/framework-bundle",
    "symfony/messenger",
    "symfony/scheduler",
    "api-platform/core",
    "easycorp/easyadmin-bundle",
    "twig/twig",
    "doctrine/orm",
    "cakephp/cakephp",
    "cakephp/authentication",
    "cakephp/queue",
    "slim/slim",
];

/// The word, the output and the tags of an App (31a; D32, D204).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub word: &'static str,
    pub output: Output,
    pub tags: Vec<String>,
}

pub(crate) fn words(apps: &Apps, at: usize) -> Words {
    let app = &apps.list[at];
    let composer = apps.composer(at);
    let names = |package: &str| composer.is_some_and(|composer| composer.names(package));
    let kind = composer.map_or("", |composer| composer.kind.as_str());
    let bin = composer.is_some_and(|composer| !composer.bin.is_empty());
    let (word, output) = match app.source {
        Source::Laravel => ("Laravel app", Output::Website),
        Source::Symfony => ("Symfony app", Output::Website),
        Source::Cake => ("CakePHP app", Output::Website),
        Source::Package if kind == "symfony-bundle" => ("Symfony bundle", Output::Library),
        Source::Package if kind == "cakephp-plugin" => ("CakePHP plugin", Output::Library),
        Source::Package if bin => ("command-line program", Output::Binary),
        Source::Package => ("Composer package", Output::Library),
        Source::Plain if names("slim/slim") => ("Slim app", Output::Website),
        Source::Plain if app.index.is_some() => ("PHP website", Output::Website),
        Source::Plain if bin => ("command-line program", Output::Binary),
        Source::Plain => ("PHP program", Output::Binary),
    };
    Words {
        word,
        output,
        tags: TAGS
            .iter()
            .filter(|tag| names(tag))
            .map(|tag| (*tag).to_owned())
            .collect(),
    }
}
