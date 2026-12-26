//! The provider of a Prisma schema (21a, "The Prisma provider"): the
//! reader reads a schema as text and finds the line `provider = "<value>"`
//! of each block `datasource <name> {`. No reader parses it in any other
//! way.

use std::collections::BTreeMap;

use crate::paths::{file_name, folder_of, in_folder};

/// The providers of the `datasource` blocks of a schema, in the order of
/// the file. A provider that is not a literal text (`env("…")`) is none.
pub(crate) fn providers(text: &str) -> Vec<String> {
    let mut list = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if !inside {
            let mut words = line.split_whitespace();
            inside = words.next() == Some("datasource")
                && words.next().is_some()
                && words.next() == Some("{");
            continue;
        }
        if line.starts_with('}') {
            inside = false;
        } else if let Some(rest) = line.strip_prefix("provider")
            && let Some(value) = rest.trim_start().strip_prefix('=')
            && let Some(value) = value.trim().strip_prefix('"')
            && let Some((value, _)) = value.split_once('"')
        {
            list.push(value.to_owned());
        }
    }
    list
}

/// One model of a schema, and its table: the one of `@@map`, else the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Model {
    pub name: String,
    pub table: String,
    pub line: u32,
    /// Each field with its type: `members TeamMember[]`.
    pub fields: Vec<(String, String)>,
}

/// The models of a schema, in the order of the file.
pub(crate) fn models(text: &str) -> Vec<Model> {
    let mut list: Vec<Model> = Vec::new();
    let mut inside = false;
    for (line, number) in text.lines().zip(1..) {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("model ").filter(|_| !inside) {
            let name = rest.trim_end_matches('{').trim().to_owned();
            inside = true;
            list.push(Model {
                table: name.clone(),
                name,
                line: number,
                fields: Vec::new(),
            });
        } else if line.starts_with('}') {
            inside = false;
        } else if inside
            && let Some(rest) = line.strip_prefix("@@map(")
            && let Some(value) = rest.split('"').nth(1)
            && let Some(last) = list.last_mut()
        {
            value.clone_into(&mut last.table);
        } else if inside && line.starts_with(char::is_alphabetic) {
            let mut words = line.split_whitespace();
            if let (Some(name), Some(kind), Some(last)) =
                (words.next(), words.next(), list.last_mut())
            {
                let kind = kind.trim_end_matches(['?', '[', ']']);
                last.fields.push((name.to_owned(), kind.to_owned()));
            }
        }
    }
    list
}

/// The Prisma schemas of an App: `prisma/schema.prisma`, `schema.prisma`
/// and `prisma/schema/*.prisma` under its folder, in byte order.
pub(crate) fn schemas<'a>(
    all: &'a BTreeMap<&'a str, Vec<String>>,
    app: &str,
) -> Vec<(&'a str, &'a [String])> {
    let folder = in_folder(app, "prisma/schema");
    all.iter()
        .filter(|(path, _)| {
            **path == in_folder(app, "prisma/schema.prisma")
                || **path == in_folder(app, "schema.prisma")
                || (folder_of(path) == folder && file_name(path).ends_with(".prisma"))
        })
        .map(|(path, list)| (*path, list.as_slice()))
        .collect()
}

/// The one provider of the schemas of an App, with the first schema that
/// gives it; `None` when the schemas give no provider or more than one.
pub(crate) fn single<'a>(schemas: &[(&'a str, &'a [String])]) -> Option<(&'a str, &'a str)> {
    let mut found: Option<(&str, &str)> = None;
    for (path, list) in schemas {
        for provider in *list {
            match found {
                None => found = Some((path, provider)),
                Some((_, one)) if one == provider => {}
                Some(_) => return None,
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{providers, schemas, single};

    #[test]
    fn the_provider_of_a_datasource_block() {
        let text = "generator client {\n  provider = \"prisma-client-js\"\n}\n\ndatasource db {\n  provider = \"postgresql\"\n  url      = env(\"DATABASE_URL\")\n}\n";
        assert_eq!(providers(text), ["postgresql"]);
        assert!(providers("datasource db {\n  provider = env(\"P\")\n}\n").is_empty());
    }

    #[test]
    fn one_two_and_no_schema() {
        let mut all: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        all.insert("a/prisma/schema.prisma", vec!["postgresql".to_owned()]);
        all.insert("b/prisma/schema/one.prisma", vec!["mysql".to_owned()]);
        all.insert("b/schema.prisma", vec!["sqlite".to_owned()]);
        all.insert("b/other/x.prisma", vec!["sqlite".to_owned()]);
        assert_eq!(
            single(&schemas(&all, "a")),
            Some(("a/prisma/schema.prisma", "postgresql"))
        );
        assert_eq!(schemas(&all, "b").len(), 2);
        assert_eq!(single(&schemas(&all, "b")), None);
        assert_eq!(single(&schemas(&all, "c")), None);
    }
}
