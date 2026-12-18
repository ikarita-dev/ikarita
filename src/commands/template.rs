//! `<name> template` (23a, D358): the description template of
//! `<name>.toml`. With a name, it writes the file at once (for agents and
//! scripts). In a terminal with no name, it serves the template view of
//! the map (23b). With no name and no terminal, it prints the state.

use serde::Serialize;

use super::Run;
use super::open::{Options, open};
use crate::errors::ErrorMessage;
use crate::messages::{settings_file, template_same, template_saved, template_state};
use crate::output::{Warning, json_document};
use crate::repository::Repository;
use crate::settings::{self, Settings, Template, custom_rule};

#[derive(Serialize)]
struct TemplateResult<'w> {
    template: Option<Template>,
    file: String,
    changed: bool,
    warnings: &'w [Warning],
}

/// Runs `template`. `(name, text)` are the name of the template and the
/// text of `--text`; `serve` is true in a terminal with no name and no
/// `--json`. Gives the exit code.
///
/// # Errors
///
/// `settings-bad`, `write-failed`, a usage error for a custom text that
/// breaks a rule, and the errors of `open` when it serves.
pub fn template(
    run: &mut Run,
    (name, text): (Option<&str>, Option<&str>),
    serve: bool,
    json: bool,
) -> Result<i32, ErrorMessage> {
    if serve {
        let options = Options {
            position: None,
            since: None,
            out: None,
            service: None,
            json: false,
            serve: true,
            template_view: true,
        };
        return open(run, &options);
    }
    if let Some(text) = text {
        custom_rule(text).map_err(bad_text)?;
    }
    let repository = Repository::open(run.folder, run.env)?;
    let root = &repository.root;
    let (template, changed) = match name.and_then(Template::of) {
        Some(template) => (Some(template), settings::write(root, template, text)?),
        None => (Settings::load_noted(root, run.output)?.template, false),
    };
    if json {
        let result = TemplateResult {
            template,
            file: settings_file(),
            changed,
            warnings: run.output.warnings(),
        };
        run.output.result(&json_document("template", &result));
        return Ok(0);
    }
    let line = match (name, template) {
        (Some(_), Some(template)) if changed => template_saved(template.title()),
        (Some(_), Some(template)) => template_same(template.title()),
        (_, template) => template_state(template.map(Template::title)),
    };
    run.output.result(&format!("{line}\n"));
    Ok(0)
}

/// `usage`: the text of `--text` breaks a rule of a custom template.
fn bad_text(rule: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        // The rule is a sentence with its full stop; the error adds one.
        &format!(
            "the text of --text is not a custom template: {}",
            rule.trim_end_matches('.')
        ),
        &format!("Run \"{} template --help\".", ikarita_model::NAME),
        Vec::new(),
    )
}
