//! The keys that the reader reads in one Wrangler file (06a): the scopes,
//! the entries of each list, the Worker names, the entries of
//! `notLookedFor`, and the errors of a key with a wrong value.

use std::collections::HashSet;

use ikarita_model::{NotLookedFor, Place, ReaderError};

use crate::entry::{DEAD_LETTER, Entry, LISTS, List, NOT_READ, Role, Slot};
use ikarita_jsonc::{Member, Node, Value};

/// What the reader takes from one Wrangler file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FileFields {
    /// The top-level `name`.
    pub name: Option<String>,
    /// The top-level `name`, and the name of the Worker of each
    /// environment.
    pub worker_names: Vec<String>,
    pub entries: Vec<Entry>,
    pub not_looked_for: Vec<NotLookedFor>,
    /// The `triggers.crons` of each scope that has the key, the top level
    /// first (21c).
    pub crons: Vec<Crons>,
    /// The name of each environment, in byte order.
    pub environments: Vec<String>,
}

/// The `triggers.crons` of one scope: the line of the key and each cron
/// expression as written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Crons {
    /// `None` for the top level.
    pub scope: Option<String>,
    pub line: u32,
    pub list: Vec<String>,
}

/// The fields of the tree of the Wrangler file at `path`, with the index
/// `file`.
///
/// # Errors
///
/// `BrokenManifest` for a key with a value of the wrong type, a missing
/// required field, an empty text, or two equal binding names (06a).
pub(crate) fn fields(path: &str, file: usize, top: &Node) -> Result<FileFields, ReaderError> {
    let mut reader = Fields {
        path,
        file,
        out: FileFields::default(),
    };
    if top.members().is_none() {
        return Err(reader.broken(None, "the top of the file is not a table".to_owned()));
    }
    let name = reader.scope(top, None)?;
    reader.out.name.clone_from(&name);
    reader.out.worker_names.extend(name.clone());
    if let Some(env) = top.member("env") {
        let Some(members) = env.node.members() else {
            return Err(reader.broken(Some(env.line), "env must be a table".to_owned()));
        };
        let mut environments: Vec<&Member> = members.iter().collect();
        environments.sort_by(|a, b| a.key.cmp(&b.key));
        for environment in environments {
            if environment.node.members().is_none() {
                let message = format!("env.{} must be a table", environment.key);
                return Err(reader.broken(Some(environment.line), message));
            }
            reader.out.environments.push(environment.key.clone());
            let own = reader.scope(&environment.node, Some(&environment.key))?;
            let worker = own.or_else(|| {
                name.as_ref()
                    .map(|top| format!("{top}-{}", environment.key))
            });
            reader.out.worker_names.extend(worker);
        }
    }
    Ok(reader.out)
}

/// True when a `script_name` can be the name of a Worker and a qualifier
/// of a stable name: no `/`, `:`, `@`, `~`, white space or control
/// character (06a, "Errors").
fn is_worker_name(text: &str) -> bool {
    !text
        .chars()
        .any(|c| matches!(c, '/' | ':' | '@' | '~') || c.is_whitespace() || c.is_control())
}

struct Fields<'a> {
    path: &'a str,
    file: usize,
    out: FileFields,
}

impl Fields<'_> {
    fn broken(&self, line: Option<u32>, message: String) -> ReaderError {
        ReaderError::BrokenManifest {
            path: self.path.to_owned(),
            line,
            message,
        }
    }

    fn not_looked_for(&mut self, text: &str, line: u32) {
        self.out.not_looked_for.push(NotLookedFor {
            text: text.to_owned(),
            place: Some(Place::line(self.path, line)),
        });
    }

    /// A text that a key must hold: a string that is not empty.
    fn text(&self, member: &Member, key: &str) -> Result<String, ReaderError> {
        match &member.node.value {
            Value::Text(text) if text.is_empty() => {
                Err(self.broken(Some(member.line), format!("{key} must not be empty")))
            }
            Value::Text(text) => Ok(text.clone()),
            _ => Err(self.broken(Some(member.line), format!("{key} must be a string"))),
        }
    }

    /// Reads one scope, and gives its `name`.
    fn scope(&mut self, table: &Node, env: Option<&str>) -> Result<Option<String>, ReaderError> {
        let prefix = env.map_or_else(String::new, |env| format!("env.{env}."));
        let name = match table.member("name") {
            Some(member) => Some(self.text(member, &format!("{prefix}name"))?),
            None => None,
        };
        for list in &LISTS {
            self.list(table, env, &prefix, list)?;
        }
        self.crons(table, env, &prefix)?;
        for member in table.members().unwrap_or_default() {
            // From 0.1.0-alpha.5, `assets` with a `directory` is read (19d).
            if member.key == "assets" && member.node.member("directory").is_some() {
                continue;
            }
            if let Some((_, text)) = NOT_READ.iter().find(|(key, _)| *key == member.key) {
                self.not_looked_for(text, member.line);
            }
        }
        Ok(name)
    }

    /// `triggers.crons` of a scope (21c): a table with a list of strings.
    fn crons(&mut self, table: &Node, env: Option<&str>, prefix: &str) -> Result<(), ReaderError> {
        let Some(triggers) = table.member("triggers") else {
            return Ok(());
        };
        if triggers.node.members().is_none() {
            let message = format!("{prefix}triggers must be a table");
            return Err(self.broken(Some(triggers.line), message));
        }
        let Some(crons) = triggers.node.member("crons") else {
            return Ok(());
        };
        let wrong = || format!("{prefix}triggers.crons must be a list of strings");
        let Value::List(items) = &crons.node.value else {
            return Err(self.broken(Some(crons.line), wrong()));
        };
        let mut list = Vec::with_capacity(items.len());
        for item in items {
            match &item.value {
                Value::Text(text) => list.push(text.clone()),
                _ => return Err(self.broken(Some(item.line), wrong())),
            }
        }
        self.out.crons.push(Crons {
            scope: env.map(str::to_owned),
            line: crons.line,
            list,
        });
        Ok(())
    }

    /// The node of a list, or `None` when the scope has no such list.
    fn list_node<'n>(
        &self,
        table: &'n Node,
        prefix: &str,
        list: &List,
    ) -> Result<Option<&'n Member>, ReaderError> {
        let mut node = table;
        let (last, containers) = list.path.split_last().unwrap_or((&"", &[]));
        for container in containers {
            let Some(member) = node.member(container) else {
                return Ok(None);
            };
            if member.node.members().is_none() {
                let message = format!("{prefix}{container} must be a table");
                return Err(self.broken(Some(member.line), message));
            }
            node = &member.node;
        }
        Ok(node.member(last))
    }

    fn list(
        &mut self,
        table: &Node,
        env: Option<&str>,
        prefix: &str,
        list: &List,
    ) -> Result<(), ReaderError> {
        let Some(member) = self.list_node(table, prefix, list)? else {
            return Ok(());
        };
        let key = format!("{prefix}{}", list.path.join("."));
        let not_a_list = format!("{key} must be a list of tables");
        let Value::List(items) = &member.node.value else {
            return Err(self.broken(Some(member.line), not_a_list));
        };
        let mut bindings = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            if item.members().is_none() {
                return Err(self.broken(Some(item.line), not_a_list));
            }
            let entry = self.entry(item, env, &format!("{key}[{index}]"), list)?;
            if let Some(binding) = &entry.binding
                && !bindings.insert(binding.clone())
            {
                let message = format!("the binding name {binding} is two times in {key}");
                return Err(self.broken(Some(entry.line), message));
            }
            if list.role == Role::Consumer
                && let Some(dead) = item.member("dead_letter_queue")
            {
                self.not_looked_for(DEAD_LETTER, dead.line);
            }
            self.out.entries.push(entry);
        }
        Ok(())
    }

    fn entry(
        &self,
        item: &Node,
        env: Option<&str>,
        key: &str,
        list: &List,
    ) -> Result<Entry, ReaderError> {
        let mut entry = Entry {
            file: self.file,
            scope: env.map(str::to_owned),
            kind: list.kind,
            role: list.role,
            binding: None,
            resource: None,
            id: None,
            script: None,
            line: item.line,
        };
        for (at, field) in list.fields.iter().enumerate() {
            let path = format!("{key}.{}", field.key);
            let value = match item.member(field.key) {
                Some(member) => {
                    if at == 0 {
                        entry.line = member.line;
                    }
                    let text = self.text(member, &path)?;
                    if field.slot == Slot::Script && !is_worker_name(&text) {
                        let message = format!("{path} is not a Worker name");
                        return Err(self.broken(Some(member.line), message));
                    }
                    Some(text)
                }
                None if field.required => {
                    return Err(self.broken(Some(item.line), format!("{path} is missing")));
                }
                None => None,
            };
            match field.slot {
                Slot::Binding => entry.binding = value,
                Slot::Resource => entry.resource = value,
                Slot::Id => entry.id = value,
                Slot::Script => entry.script = value,
            }
        }
        Ok(entry)
    }
}

#[cfg(test)]
mod tests;
