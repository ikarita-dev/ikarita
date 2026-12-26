use super::livewire::Called;
use crate::apps::{App, Source};
use crate::paths::{folder_of, in_folder};

/// What one template names: another template or a file for the browser.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Named {
    Template(String),
    /// The path that the browser asks for, from the static folder.
    Browser(String),
    /// A component of Livewire.
    Component(Called),
}

/// The component that a list of names is.
pub(super) fn component(named: &[Named]) -> Option<&Called> {
    match named {
        [Named::Component(called)] => Some(called),
        _ => None,
    }
}

/// The words of Blade before the name of a template.
const BLADE: [&str; 6] = [
    "@include(",
    "@includeIf(",
    "@extends(",
    "@component(",
    "@each(",
    "@includeWhen(",
];
/// The functions of Laravel before a file of `public`.
const ASSETS: [&str; 3] = ["asset(", "mix(", "secure_asset("];

/// The templates and the files for the browser that a template names by a
/// fixed text, with their lines: the paths from the root of the repository
/// that can be the file. The caller takes the first one that is there.
pub(super) fn of(app: &App, path: &str, text: &str) -> Vec<(u32, Vec<Named>)> {
    let mut found = Vec::new();
    let mut add = |line: u32, name: Vec<Named>| found.push((line, name));
    let mut comment = false;
    for (line, number) in text.lines().zip(1..) {
        // A comment of Blade can have many lines.
        if app.source == Source::Laravel {
            if comment {
                comment = !line.contains("--}}");
                continue;
            }
            if line.trim_start().starts_with("{{--") {
                comment = !line.contains("--}}");
                continue;
            }
        }
        if line.trim_start().starts_with("//") {
            continue;
        }
        if app.source == Source::Laravel {
            for word in BLADE {
                for rest in after(line, word) {
                    // The condition is before the name.
                    let rest = if word == "@includeWhen(" {
                        rest.split_once(',').map_or("", |(_, rest)| rest)
                    } else {
                        rest
                    };
                    if let Some(name) = quoted(rest).filter(|name| !name.contains("::")) {
                        add(number, blade(app, &name.replace('.', "/")));
                    }
                }
            }
            for rest in after(line, "<x-") {
                let end = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_')));
                let name = rest[..end.unwrap_or(rest.len())].replace('.', "/");
                if !name.is_empty() {
                    let mut names = blade(app, &format!("components/{name}"));
                    names.extend(blade(app, &format!("components/{name}/index")));
                    add(number, names);
                }
            }
            for called in livewire(line) {
                add(number, vec![Named::Component(called)]);
            }
            for name in ASSETS
                .iter()
                .flat_map(|word| after(line, word))
                .filter_map(quoted)
            {
                add(number, vec![browser(name)]);
            }
        } else {
            for name in after(line, "->element(").filter_map(quoted) {
                add(
                    number,
                    cake(app, &format!("element/{name}"), "Element", name),
                );
            }
            for name in after(line, "->extend(").filter_map(quoted) {
                let own = folder_of(path);
                let names = match name.strip_prefix('/') {
                    Some(name) => cake(app, name, "", name),
                    None => [".php", ".ctp"]
                        .map(|end| Named::Template(in_folder(own, &format!("{name}{end}"))))
                        .to_vec(),
                };
                add(number, names);
            }
            for (word, folder, end) in [("->script(", "js", ".js"), ("->css(", "css", ".css")] {
                for rest in after(line, word) {
                    for name in list(rest) {
                        let name = match name.strip_prefix('/') {
                            Some(name) => name.to_owned(),
                            None => format!("{folder}/{name}"),
                        };
                        let whole = if name.ends_with(end) {
                            name
                        } else {
                            format!("{name}{end}")
                        };
                        add(number, vec![browser(&whole)]);
                    }
                }
            }
        }
        for name in ["src=", "href="].iter().flat_map(|word| after(line, word)) {
            if let Some(name) = quoted(name).filter(|name| name.starts_with('/')) {
                add(number, vec![browser(name)]);
            }
        }
    }
    found
}

/// The components of Livewire in a line: `<livewire:orders.row />`,
/// `@livewire('orders.row')` and `@livewire(\App\Livewire\Row::class)`.
fn livewire(line: &str) -> Vec<Called> {
    let tags = after(line, "<livewire:").map(|rest| {
        let end =
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | ':')));
        rest[..end.unwrap_or(rest.len())].to_owned()
    });
    let tags = tags.filter(|name| !matches!(name.as_str(), "" | "dynamic-component" | "is"));
    let calls = after(line, "@livewire(").filter_map(|rest| {
        let end = rest.find([',', ')']).unwrap_or(rest.len());
        let first = rest[..end].trim();
        if let Some(class) = first.strip_suffix("::class") {
            // A short name can be of any namespace.
            let class = class.trim_start_matches('\\');
            return class
                .contains('\\')
                .then(|| Called::Class(class.to_owned()));
        }
        // `'row' . $kind` is no fixed name.
        let name = quoted(first).filter(|name| first.len() == name.len() + 2)?;
        Some(Called::Name(name.to_owned()))
    });
    tags.map(Called::Name).chain(calls).collect()
}

/// The text after each place of a word in a line.
fn after<'l>(line: &'l str, word: &str) -> impl Iterator<Item = &'l str> {
    let ends: Vec<usize> = line
        .match_indices(word)
        .map(|(at, _)| at + word.len())
        .collect();
    ends.into_iter().map(move |at| &line[at..])
}

/// The fixed text at the start: `'menu'`, with no variable in it.
fn quoted(rest: &str) -> Option<&str> {
    let rest = rest.trim_start();
    let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (name, _) = rest[1..].split_once(quote)?;
    let fixed = !name.is_empty() && !name.contains(['$', '{', '<', '\\']) && !name.contains("//");
    (fixed && !name.split('/').any(|piece| piece == "..")).then_some(name)
}

/// One text, or each text of a list on the same line.
fn list(rest: &str) -> Vec<&str> {
    let rest = rest.trim_start();
    let Some(inside) = rest.strip_prefix('[') else {
        return quoted(rest).into_iter().collect();
    };
    let inside = inside.split(']').next().unwrap_or_default();
    inside.split(',').filter_map(quoted).collect()
}

fn blade(app: &App, name: &str) -> Vec<Named> {
    let root = in_folder(&app.folder, "resources/views");
    [".blade.php", ".php"]
        .map(|end| Named::Template(in_folder(&root, &format!("{name}{end}"))))
        .to_vec()
}

/// A template of CakePHP by its path, in the folders of each version. A
/// name of a plugin (`Shop.menu`) gives nothing.
fn cake(app: &App, path: &str, old: &str, name: &str) -> Vec<Named> {
    if name.contains('.') {
        return Vec::new();
    }
    let older = if old.is_empty() {
        path.to_owned()
    } else {
        format!("{old}/{name}")
    };
    vec![
        Named::Template(in_folder(&app.folder, &format!("templates/{path}.php"))),
        Named::Template(in_folder(&app.folder, &format!("src/Template/{older}.ctp"))),
    ]
}

fn browser(name: &str) -> Named {
    let name = name.split(['?', '#']).next().unwrap_or(name);
    Named::Browser(name.trim_start_matches('/').to_owned())
}
