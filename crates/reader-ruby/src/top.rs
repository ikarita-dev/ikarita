//! The line of the description of a Ruby file for the preview of the
//! template view (27b, "The preview"): the class or module that the file
//! is named after, else the first one. A scan of the lines, with no
//! parse: the server answers at once.

use crate::index::underscore;

/// The line (from 1) of the class or module that the file at the path is
/// named after, else of its first class or module; `None` for a file with
/// none. In `config/application.rb` of a Rails app it is the first
/// module, `module <App>` (27b, the template of a Rails app).
#[must_use]
pub fn top_line(path: &str, text: &str) -> Option<u32> {
    let rails = path == "config/application.rb" || path.ends_with("/config/application.rb");
    let stem = path
        .rsplit('/')
        .next()
        .and_then(|name| name.strip_suffix(".rb"))
        .unwrap_or("");
    let mut first = None;
    for (at, line) in text.lines().enumerate() {
        let rest = line.trim_start();
        let Some(name) = rest
            .strip_prefix("class ")
            .or_else(|| rest.strip_prefix("module "))
        else {
            continue;
        };
        let name: String = name
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':')
            .collect();
        if !name.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        let number = u32::try_from(at + 1).unwrap_or(u32::MAX);
        if rails && rest.starts_with("module ") {
            return Some(number);
        }
        let last = name.rsplit("::").next().unwrap_or(&name);
        if underscore(last) == stem {
            return Some(number);
        }
        first.get_or_insert(number);
    }
    first
}

#[cfg(test)]
mod tests {
    use super::top_line;

    #[test]
    fn the_line_of_the_own_class_or_of_the_module_of_a_rails_app() {
        let text = "module Billing\n  class Refund\n  end\nend\n";
        assert_eq!(top_line("app/services/billing/refund.rb", text), Some(2));
        assert_eq!(top_line("app/services/other.rb", text), Some(1));
        let app = "require_relative \"boot\"\n\nmodule Shop\n  class Application < Rails::Application\n  end\nend\n";
        assert_eq!(top_line("config/application.rb", app), Some(3));
        assert_eq!(
            top_line("lib/http_client.rb", "class HTTPClient\nend\n"),
            Some(1)
        );
        assert_eq!(top_line("bin/run.rb", "puts 1\n"), None);
    }
}
