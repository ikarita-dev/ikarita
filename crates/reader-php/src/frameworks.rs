use crate::apps::{App, Source};
use crate::paths::below;

/// The folders of each framework that have a word of their own (31b, D559),
/// from the App folder, with the names of its documentation.
const LARAVEL: [(&str, &str); 15] = [
    ("app/Models", "Eloquent models"),
    ("app/Http/Controllers", "Laravel controllers"),
    ("app/Http/Middleware", "Laravel middleware"),
    ("app/Http/Requests", "form requests"),
    ("app/Jobs", "queued jobs"),
    ("app/Events", "Laravel events"),
    ("app/Listeners", "event listeners"),
    ("app/Mail", "Laravel mails"),
    ("app/Notifications", "Laravel notifications"),
    ("app/Policies", "Laravel policies"),
    ("app/Providers", "service providers"),
    ("app/Console/Commands", "Artisan commands"),
    ("app/View/Components", "Blade components"),
    ("app/Livewire", "Livewire components"),
    ("app/Http/Livewire", "Livewire components"),
];
const SYMFONY: [(&str, &str); 11] = [
    ("src/Entity", "Doctrine entities"),
    ("src/Controller", "Symfony controllers"),
    ("src/Repository", "Doctrine repositories"),
    ("src/Form", "Symfony forms"),
    ("src/Command", "Symfony commands"),
    ("src/EventSubscriber", "event listeners"),
    ("src/EventListener", "event listeners"),
    ("src/Message", "Messenger messages"),
    ("src/MessageHandler", "message handlers"),
    ("src/Security", "Symfony security"),
    ("src/Twig", "Twig extensions"),
];
const CAKE: [(&str, &str); 12] = [
    ("src/Model/Table", "CakePHP tables"),
    ("src/Model/Entity", "CakePHP entities"),
    ("src/Model/Behavior", "CakePHP behaviors"),
    ("src/Controller", "CakePHP controllers"),
    ("src/Controller/Component", "CakePHP components"),
    ("src/Command", "CakePHP commands"),
    ("src/Mailer", "CakePHP mailers"),
    ("src/Middleware", "CakePHP middleware"),
    ("src/Form", "CakePHP forms"),
    ("src/View/Helper", "view helpers"),
    ("src/View/Cell", "view cells"),
    ("plugins", "CakePHP plugins"),
];

fn known(app: &App) -> &'static [(&'static str, &'static str)] {
    match app.source {
        Source::Laravel => &LARAVEL,
        Source::Symfony => &SYMFONY,
        Source::Cake => &CAKE,
        Source::Package | Source::Plain => &[],
    }
}

/// The word of a known folder of an App, or `None`.
pub(crate) fn folder_word(app: &App, folder: &str) -> Option<&'static str> {
    let inside = below(&app.folder, folder);
    known(app)
        .iter()
        .find(|(known, _)| *known == inside)
        .map(|(_, word)| *word)
}
