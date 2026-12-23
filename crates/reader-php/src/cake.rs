use crate::apps::{App, Apps, Source};
use crate::parse::{Convention, Named, PhpFile};
use crate::paths::in_folder;

/// The full class name of a word that CakePHP resolves by its convention
/// (31c, D567), or `None`: another framework, or a property that is not the
/// default table of the controller.
pub(crate) fn class_of(
    apps: &Apps,
    at: usize,
    file: &PhpFile,
    word: &Convention,
) -> Option<String> {
    let app = &apps.list[at];
    if !is_cake(apps, at) {
        return None;
    }
    let (space, name) = if word.named == Named::Property {
        let (space, controller) = file.decls.iter().find_map(|decl| {
            let (space, rest) = decl.name.split_once("\\Controller\\")?;
            Some((space, rest.rsplit('\\').next()?.strip_suffix("Controller")?))
        })?;
        if controller != word.word {
            return None;
        }
        (space.to_owned(), controller)
    } else {
        match word.word.rsplit_once('.') {
            Some((plugin, name)) => (plugin.replace('/', "\\"), name),
            None => (namespace(apps, at, app)?, word.word.as_str()),
        }
    };
    let (folder, end) = match word.named {
        Named::Table | Named::Property => ("Model\\Table", "Table"),
        Named::Component => ("Controller\\Component", "Component"),
        Named::Behavior => ("Model\\Behavior", "Behavior"),
    };
    Some(format!("{space}\\{folder}\\{name}{end}"))
}

/// True for a CakePHP app or plugin.
pub(crate) fn is_cake(apps: &Apps, at: usize) -> bool {
    apps.list[at].source == Source::Cake
        || apps
            .composer(at)
            .is_some_and(|composer| composer.kind == "cakephp-plugin")
}

/// The namespace of `src/`, where CakePHP looks for a word with no plugin.
pub(crate) fn namespace(apps: &Apps, at: usize, app: &App) -> Option<String> {
    let src = in_folder(&app.folder, "src");
    apps.composer(at)?
        .autoload
        .psr4
        .iter()
        .find(|(_, folders)| folders.contains(&src))
        .map(|(prefix, _)| prefix.trim_end_matches('\\').to_owned())
}

/// The words of a name in lowercase with a sign between them, as the
/// `Inflector` of CakePHP: `OrderItems` is `order-items`.
pub(crate) fn delimited(name: &str, sign: char) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    let mut before = ' ';
    for c in name.chars() {
        let c = if matches!(c, '_' | '-') { sign } else { c };
        if c.is_ascii_uppercase() && before.is_alphanumeric() {
            out.push(sign);
        }
        out.extend(c.to_lowercase());
        before = c;
    }
    out
}
