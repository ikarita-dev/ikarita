//! The templates that a file of code names (33f): `render`, the partials of
//! a stream, the layout of a class and the template of an e-mail. A name
//! that is not a fixed text gives nothing.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{line_of, symbol_or_text, text};

mod layout;

use layout::{asked_layout, covered, own_view};

/// What a name says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ShownKind {
    /// A template: `render :edit`, `render "shared/error"`.
    Template,
    /// A partial, whose file starts with `_`.
    Partial,
    /// A page of Inertia: `render inertia: "Bikes/Index"`.
    Inertia,
    /// The layout of the class for each of its actions.
    Layout,
    /// A layout that the text of the code does not say, or none.
    OpenLayout,
    /// `template_name:` and `template_path:` of an e-mail.
    MailName,
    MailPath,
}

/// One name of a template.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ShownName {
    pub kind: ShownKind,
    pub name: String,
    pub line: u32,
    /// True when no condition of its method is around it.
    pub always: bool,
    /// `html` of `formats: :html`, or `json` in `format.json { … }`: a format
    /// that Rails never answers with a view of HTML.
    pub format: Option<String>,
    /// The layout that the call names itself; no text for `layout: false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// The actions of `layout false, only: :index`, or the ones of `except:`
    /// with `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<(bool, Vec<String>)>,
}

impl ShownName {
    /// True when the layout of a class is for this action.
    pub(crate) fn covers(&self, action: &str) -> bool {
        let actions = self.actions.as_ref();
        actions.is_none_or(|(only, names)| names.iter().any(|own| own == action) == *only)
    }
}

const DATA: [&str; 7] = ["json", "xml", "csv", "text", "rss", "atom", "ics"];

/// The one format that a call asks for with `formats:`, else the format
/// around it, when it is one of data.
fn asked_format(call: Node<'_>, source: &str) -> Option<String> {
    let arguments = call.child_by_field_name("arguments")?;
    if let Some(own) = option(arguments, "formats", source) {
        let is_one = own.kind() == "array" && own.named_child_count() == 1;
        let own = own.named_child(0).filter(|_| is_one).unwrap_or(own);
        return symbol_or_text(own, source);
    }
    let mut outer = call.parent();
    while let Some(own) = outer {
        match own.kind() {
            "method" | "singleton_method" | "class" => return None,
            "call" => {
                let is = |field: &str| own.child_by_field_name(field);
                let of = is("receiver").map(|own| text(own, source));
                let name = is("method").map_or("", |own| text(own, source));
                if is("block").is_some() && matches!(of, Some("format" | "wants" | "respond")) {
                    return DATA.contains(&name).then(|| name.to_owned());
                }
            }
            _ => {}
        }
        outer = own.parent();
    }
    None
}

/// True for a call of `render` that says only how to show the view of its
/// action.
pub(super) fn names_own_view(call: Node<'_>, arguments: Node<'_>, source: &str) -> bool {
    own_view(call, arguments, source).is_some()
}

/// The nodes whose code does not always run.
const CONDITIONS: [&str; 13] = [
    "if",
    "unless",
    "elsif",
    "else",
    "if_modifier",
    "unless_modifier",
    "conditional",
    "case",
    "case_match",
    "while",
    "until",
    "rescue",
    "binary",
];

/// The option `key:` of a call.
fn option<'t>(arguments: Node<'t>, key: &str, source: &str) -> Option<Node<'t>> {
    let mut cursor = arguments.walk();
    arguments
        .named_children(&mut cursor)
        .filter(|pair| pair.kind() == "pair")
        .find(|pair| {
            let own = pair.child_by_field_name("key");
            own.is_some_and(|own| text(own, source).trim_matches(':') == key)
        })
        .and_then(|pair| pair.child_by_field_name("value"))
}

/// The names of templates in one call. `above` are the kinds of the nodes
/// around it.
pub(super) fn names(
    call: Node<'_>,
    method: &str,
    receiver: Option<&str>,
    above: &[&str],
    source: &str,
) -> Vec<ShownName> {
    let of_stream = receiver.is_some_and(|receiver| receiver.starts_with("turbo_stream"));
    let is_known = match receiver {
        None => matches!(method, "render" | "render_to_string" | "layout" | "mail"),
        Some(_) => of_stream,
    };
    let Some(arguments) = call.child_by_field_name("arguments").filter(|_| is_known) else {
        return Vec::new();
    };
    let own = above.iter().rposition(|kind| *kind == "method");
    let inside = own.map_or(&[][..], |at| &above[at..]);
    let always = !inside.iter().any(|kind| CONDITIONS.contains(kind));
    let line = line_of(call);
    let format = asked_format(call, source);
    let made = |kind, name: String| ShownName {
        kind,
        name,
        line,
        always,
        format: format.clone(),
        layout: asked_layout(arguments, source),
        actions: None,
    };
    let first = arguments.named_child(0);
    if method == "layout" {
        // In a method it is something else.
        let Some(first) = first.filter(|_| own.is_none()) else {
            return Vec::new();
        };
        let covered = covered(arguments, source);
        let fixed = super::fixed_text(first, source).filter(|_| covered.is_some());
        let own = match fixed {
            Some(name) => made(ShownKind::Layout, name),
            None => made(ShownKind::OpenLayout, String::new()),
        };
        return vec![ShownName {
            actions: covered.flatten(),
            ..own
        }];
    }
    let options: &[(&str, ShownKind)] = match (method, of_stream) {
        ("mail", false) => &[
            ("template_name", ShownKind::MailName),
            ("template_path", ShownKind::MailPath),
        ],
        (_, true) => &[
            ("partial", ShownKind::Partial),
            ("template", ShownKind::Template),
        ],
        _ => &[
            ("action", ShownKind::Template),
            ("template", ShownKind::Template),
            ("partial", ShownKind::Partial),
            ("inertia", ShownKind::Inertia),
        ],
    };
    let mut found = Vec::new();
    if method != "mail"
        && !of_stream
        && let Some(name) = first.and_then(|first| symbol_or_text(first, source))
    {
        found.push(made(ShownKind::Template, name));
    }
    found.extend(options.iter().filter_map(|(key, kind)| {
        let name = symbol_or_text(option(arguments, key, source)?, source)?;
        Some(made(*kind, name))
    }));
    found.retain(|shown| !shown.name.is_empty());
    if method == "render"
        && !of_stream
        && let Some(name) = own_view(call, arguments, source)
    {
        found.push(made(ShownKind::Template, name));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::ShownKind;
    use crate::parse::RbParser;

    fn names(source: &str) -> Vec<(ShownKind, String, u32, bool)> {
        let file = RbParser::new().expect("parser").code(source);
        let found = file.shown.into_iter();
        found
            .map(|shown| (shown.kind, shown.name, shown.line, shown.always))
            .collect()
    }

    #[test]
    fn each_form_of_a_template_in_a_controller_is_read() {
        let source = "\
class BikesController < ApplicationController
  layout \"desk\"

  def create
    if @bike.save
      redirect_to @bike
    else
      render :new, status: :unprocessable_entity
    end
  end

  def show
    render \"shared/bike\"
  end

  def move
    respond_to do |format|
      format.turbo_stream { render turbo_stream: turbo_stream.replace(@bike, partial: \"bikes/bike\") }
      format.html { render template: 'bikes/moved' }
    end
  end

  def app
    render inertia: \"Bikes/Index\"
    render json: @bike
    render @bike
    render \"bikes/#{kind}\"
  end
end
";
        let one = |kind, name: &str, line, always| (kind, name.to_owned(), line, always);
        assert_eq!(
            names(source),
            [
                one(ShownKind::Layout, "desk", 2, true),
                one(ShownKind::Template, "new", 8, false),
                one(ShownKind::Template, "shared/bike", 13, true),
                one(ShownKind::Partial, "bikes/bike", 18, true),
                one(ShownKind::Template, "bikes/moved", 19, true),
                one(ShownKind::Inertia, "Bikes/Index", 24, true),
            ]
        );
    }

    #[test]
    fn a_layout_that_the_code_does_not_say_is_open() {
        for source in ["layout :own", "layout false", "layout \"a\", if: :own?"] {
            let source = format!("class A < B\n  {source}\nend\n");
            assert_eq!(names(&source)[0].0, ShownKind::OpenLayout, "{source}");
        }
        assert_eq!(
            names("class A\n  def x\n    layout \"a\"\n  end\nend\n"),
            []
        );
    }

    #[test]
    fn an_e_mail_can_name_its_template() {
        let source = "class M < ApplicationMailer\n  def a\n    mail(to: x, template_name: \"b\", template_path: \"c\")\n  end\nend\n";
        let found = names(source);
        assert_eq!(found[0].0, ShownKind::MailName);
        assert_eq!(
            (found[1].0, found[1].1.as_str()),
            (ShownKind::MailPath, "c")
        );
    }
}
