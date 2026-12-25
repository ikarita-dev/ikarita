//! The settings that a file of code gives with `=` (33f): the table of a
//! model, and how the app sends its e-mails. Only the name of a method of
//! delivery is read, never the value of another setting.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// What a setting gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SettingKind {
    /// `self.table_name = "people"`; `None` for a text that is not fixed.
    Table(Option<String>),
    /// `config.action_mailer.delivery_method = :smtp`, the same.
    Delivery(Option<String>),
    /// `config.action_mailer.smtp_settings = …`: the app has a server for
    /// its e-mails. Its values are not read.
    Smtp,
    /// `config.active_storage.service = :amazon`, the same.
    Storage(Option<String>),
    /// `config.omniauth :google_oauth2` and `provider :google_oauth2`: how a
    /// person signs in. Its keys are not read.
    SignIn(String),
}

/// One setting.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Setting {
    pub kind: SettingKind,
    pub line: u32,
    /// The index of its nesting in `RbFile::nestings`.
    pub nesting: u32,
}

/// The setting of an assignment, or `None`.
pub(super) fn setting(node: Node<'_>, source: &str, nesting: u32) -> Option<Setting> {
    let left = text(node.child_by_field_name("left")?, source);
    let value = || {
        let right = node.child_by_field_name("right")?;
        match right.kind() {
            "simple_symbol" => Some(text(right, source).trim_start_matches(':').to_owned()),
            _ => fixed_text(right, source),
        }
    };
    let kind = match left.rsplit_once('.')? {
        ("self", "table_name") => SettingKind::Table(value()),
        (of, name) if of.ends_with("action_mailer") || of.ends_with("ActionMailer::Base") => {
            match name {
                "delivery_method" => SettingKind::Delivery(value()),
                "smtp_settings" => SettingKind::Smtp,
                _ => return None,
            }
        }
        (of, "service") if of.ends_with("active_storage") => SettingKind::Storage(value()),
        _ => return None,
    };
    Some(Setting {
        kind,
        line: line_of(node),
        nesting,
    })
}

/// The setting of a call with this method: the name of a way to sign in.
pub(super) fn sign_in(
    method: &str,
    arguments: Option<Node<'_>>,
    source: &str,
    nesting: u32,
) -> Option<Setting> {
    if !matches!(method, "omniauth" | "provider") {
        return None;
    }
    let name = arguments?.named_child(0)?;
    (name.kind() == "simple_symbol").then(|| Setting {
        kind: SettingKind::SignIn(text(name, source).trim_start_matches(':').to_owned()),
        line: line_of(name),
        nesting,
    })
}

/// The services of a `config/storage.yml`: the name of each one, its class,
/// and the line of the class. No other value is read.
pub(crate) fn stores(source: &str) -> Vec<(String, String, u32)> {
    let mut found = Vec::new();
    let mut name = None;
    for (line, at) in source.lines().zip(1..) {
        let line = line.split(" #").next().unwrap_or(line).trim_end();
        if !line.starts_with([' ', '\t', '#', '-']) && !line.is_empty() {
            name = line.strip_suffix(':');
        } else if let (Some(name), Some(class)) = (name, line.trim_start().strip_prefix("service:"))
        {
            let class = class.trim().trim_matches(['"', '\'']);
            if class.chars().all(|c| c.is_ascii_alphanumeric()) {
                found.push((name.to_owned(), class.to_owned(), at));
            }
        }
    }
    found
}

/// The names of the tables in `db/schema.rb` or in a file of SQL: each
/// `create_table "bikes"` and each `CREATE TABLE public.bikes`.
pub(crate) fn tables(source: &str) -> Vec<String> {
    let mut found: Vec<String> = source.lines().filter_map(table).collect();
    found.sort();
    found.dedup();
    found
}

fn table(line: &str) -> Option<String> {
    let line = line.trim_start();
    let name = if let Some(rest) = line.strip_prefix("create_table") {
        let rest = rest.trim_start_matches([' ', '(']);
        rest.split([',', ' ', ')']).next()?
    } else {
        let rest = line.strip_prefix("CREATE TABLE ")?;
        let rest = rest.strip_prefix("IF NOT EXISTS ").unwrap_or(rest);
        let name = rest.split([' ', '(']).next()?;
        name.rsplit('.').next()?
    };
    let name = name.trim_matches(['"', '\'', '`', ':']);
    let is_plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
    (!name.is_empty() && name.chars().all(is_plain)).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{SettingKind, stores, tables};
    use crate::parse::RbParser;

    #[test]
    fn the_tables_of_a_schema_and_of_a_file_of_sql() {
        let schema = "  create_table \"bikes\", force: :cascade do |t|\n    t.string \"name\"\n  create_table :parts do |t|\n  # create_table \"old\"\n";
        assert_eq!(tables(schema), ["bikes", "parts"]);
        let sql = "CREATE TABLE public.bikes (\nCREATE TABLE IF NOT EXISTS \"parts\" (id INTEGER);\nCREATE TABLE `tools` (\nCREATE INDEX x ON bikes;\n";
        assert_eq!(tables(sql), ["bikes", "parts", "tools"]);
    }

    #[test]
    fn a_setting_keeps_a_name_and_never_another_value() {
        let file = RbParser::new().expect("parser").code(
            "class Person < ApplicationRecord\n  self.table_name = \"people_old\"\nend\nclass Open < ApplicationRecord\n  self.table_name = NAME\nend\nconfig.action_mailer.delivery_method = :smtp\nActionMailer::Base.smtp_settings = { password: \"x\" }\nconfig.action_mailer.perform_caching = false\nother.delivery_method = :smtp\n",
        );
        let found: Vec<(&SettingKind, u32)> = file
            .settings
            .iter()
            .map(|own| (&own.kind, own.line))
            .collect();
        assert_eq!(
            found,
            [
                (&SettingKind::Table(Some("people_old".to_owned())), 2),
                (&SettingKind::Table(None), 5),
                (&SettingKind::Delivery(Some("smtp".to_owned())), 7),
                (&SettingKind::Smtp, 8),
            ]
        );
        let nesting = &file.nestings[file.settings[0].nesting as usize];
        assert_eq!(nesting[0], "Person");
    }

    #[test]
    fn a_way_to_sign_in_and_a_store_keep_their_name_only() {
        let file = RbParser::new().expect("parser").code(
            "Devise.setup do |config|\n  config.omniauth :google_oauth2, ENV[\"ID\"], \"secret\"\n  config.omniauth name\nend\nuse OmniAuth::Builder do\n  provider :twitter2, \"key\"\nend\nconfig.active_storage.service = :amazon\n",
        );
        let found: Vec<&SettingKind> = file.settings.iter().map(|own| &own.kind).collect();
        assert_eq!(
            found,
            [
                &SettingKind::SignIn("google_oauth2".to_owned()),
                &SettingKind::SignIn("twitter2".to_owned()),
                &SettingKind::Storage(Some("amazon".to_owned())),
            ]
        );
        let store = "# service: Old\nlocal:\n  service: Disk\n  root: <%= Rails.root %>\namazon: # files\n  service: S3\n  secret_access_key: x\n";
        let own = |name: &str, class: &str, line| (name.to_owned(), class.to_owned(), line);
        assert_eq!(
            stores(store),
            [own("local", "Disk", 3), own("amazon", "S3", 6)]
        );
    }
}
