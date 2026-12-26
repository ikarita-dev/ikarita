//! The folders that a Rails app loads beside `app/` and `lib/` (33h):
//! `config.autoload_paths << Rails.root.join("extras")`.

/// The most lines of one statement.
const LINES: usize = 12;

/// The folders of `autoload_paths` and `eager_load_paths`, from the folder
/// of the app. A path that the code computes gives none.
pub(super) fn folders(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    for (at, line) in lines.iter().enumerate() {
        let named = ["autoload_paths", "eager_load_paths"];
        if line.starts_with('#') || !named.iter().any(|name| line.contains(name)) {
            continue;
        }
        let mut open = 0;
        for line in lines[at..].iter().take(LINES) {
            if !line.starts_with('#') {
                of_line(line, &mut found);
                let count = |signs: [char; 2]| line.matches(signs).count();
                open += count(['(', '[']);
                open = open.saturating_sub(count([')', ']']));
            }
            if open == 0 {
                break;
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

fn of_line(line: &str, found: &mut Vec<String>) {
    // `"#{root}/extras"` and `#{config.root}/app/forms`.
    for (at, end) in line.match_indices("root}/") {
        let rest = &line[at + end.len()..];
        let ends = |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')' | ']' | ',');
        add(rest.split(ends).next().unwrap_or(rest), found);
    }
    // `Rails.root.join("extras")` and `root.join("app", "forms")`.
    for (at, word) in line.match_indices("root.join(") {
        let rest = &line[at + word.len()..];
        let rest = rest.split(')').next().unwrap_or(rest);
        let names: Vec<&str> = rest
            .split(',')
            .map(|name| name.trim().trim_matches(['"', '\'']))
            .collect();
        add(&names.join("/"), found);
    }
}

fn add(folder: &str, found: &mut Vec<String>) {
    let folder = folder.trim_end_matches('/');
    let is_plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/');
    if !folder.is_empty() && folder.chars().all(is_plain) {
        found.push(folder.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::folders;

    #[test]
    fn the_folders_that_the_app_loads() {
        let push = "config.autoload_paths.push(\n  \"#{root}/extras\",\n  \"#{root}/lib\"\n)\n\"#{root}/no\"\n";
        assert_eq!(folders(push), ["extras", "lib"]);
        let join = "config.eager_load_paths << Rails.root.join('app', 'forms')\n";
        assert_eq!(folders(join), ["app/forms"]);
        let words = "config.autoload_paths += %W[#{config.root}/extras #{config.root}/engines/x]\n";
        assert_eq!(folders(words), ["engines/x", "extras"]);
        assert!(folders("# config.autoload_paths << Rails.root.join(\"x\")\n").is_empty());
        assert!(folders("config.autoload_paths += Dir[Rails.root.join('app', '*')]\n").is_empty());
    }
}
