//! Where the migrations of a PHP app make each table (36b): Laravel
//! (`Schema::create`), CakePHP and Phinx (`$this->table(…)->create()`), and
//! the texts of SQL. The code never runs: a table whose name is not a fixed
//! text has no place.

use std::collections::BTreeMap;

use ikarita_model::sql::{self, Schema};
use ikarita_model::{Place, TableMade};

mod tokens;

use tokens::{Token, line_at, tokens};

use crate::child::PhpFiles;
use crate::paths::{file_name, is_php};

/// The most bytes of one migration.
const BYTES: usize = 4 * 1024 * 1024;

/// The tables that the repository makes.
pub(crate) fn tables_made(repo: &[String], files: &PhpFiles) -> Vec<TableMade> {
    let mut schema = Schema::default();
    let read = |path: &str| {
        let bytes = files.bytes(path, BYTES).ok()?;
        (bytes.len() <= BYTES).then(|| String::from_utf8(bytes).ok())?
    };
    for path in sql::schema_files(repo.iter()) {
        if let Some(text) = read(path).filter(|text| sql::makes_tables(text)) {
            let place = |line: u32, _: &str| Some(Place::line(path, line + 1));
            schema.read_at(sql::without_down(&text), &place);
        }
    }
    let mut migrations: Vec<&String> = repo.iter().filter(|path| is_migration(path)).collect();
    // The frameworks run them in the order of the names of the files.
    migrations.sort_by_key(|path| (file_name(path), path.as_str()));
    for path in migrations {
        if let Some(text) = read(path) {
            migration(&mut schema, path, &text);
        }
    }
    let mut all = schema.all_made();
    for own in &mut all {
        // The builder of a framework can change the columns, and this reader
        // does not read them yet: a list of the SQL only could be wrong.
        own.columns = None;
        own.relations = None;
    }
    all
}

/// True for a PHP file in a folder of migrations, and not of the tests.
fn is_migration(path: &str) -> bool {
    let mut folders = path.split('/').rev().skip(1);
    is_php(path)
        && !sql::is_not_schema(path)
        && folders.any(|folder| folder.eq_ignore_ascii_case("migrations"))
}

/// A table that a variable or a call holds, with the byte of its statement.
#[derive(Clone)]
struct Held<'t> {
    name: &'t str,
    /// Where the name is: the statement can have more lines.
    named: usize,
    start: usize,
    comment: Option<(String, Place)>,
}

fn migration(schema: &mut Schema, path: &str, text: &str) {
    let all = tokens(text);
    let place = |start: usize| Place::line(path, line_at(text, start));
    let mut held: BTreeMap<&str, Held<'_>> = BTreeMap::new();
    let mut is_down = false;
    let mut at = 0;
    while at < all.len() {
        let rest = &all[at..];
        let own = at;
        at += 1;
        match rest {
            // A closure has no name.
            [Token::Word("function", _), Token::Word(name, _), ..] => {
                is_down = matches!(*name, "down" | "safeDown");
                held.clear();
            }
            _ if is_down => {}
            [Token::Word("Schema", start), Token::Sign("::"), ..] => {
                let mut chain = own + 2;
                while let Some((method, open, next)) = call(&all, chain) {
                    let to = second(&all, open);
                    match (method, all.get(open + 1)) {
                        ("create", Some(Token::Text(name, _))) if is_only(&all, open + 1) => {
                            schema.make(name, place(*start), sql::comment_above(text, *start));
                            let inside = &all[open..next];
                            if let Some((words, start)) = comment_of(inside) {
                                schema.comment(name, words, place(start));
                            }
                        }
                        ("drop" | "dropIfExists", Some(Token::Text(name, _))) => schema.drop(name),
                        ("rename", Some(Token::Text(name, _))) => {
                            if let Some(to) = to {
                                schema.rename(name, to);
                            }
                        }
                        _ => {}
                    }
                    if !matches!(all.get(next), Some(Token::Sign("->"))) {
                        break;
                    }
                    chain = next + 1;
                }
            }
            // `$this->table('books', […])` and what the chain does with it.
            [
                Token::Variable("$this", start),
                Token::Sign("->"),
                Token::Word("table", _),
                Token::Sign("("),
                Token::Text(name, named),
                ..,
            ] if is_only(&all, own + 4) => {
                let next = after(&all, own + 3);
                let options = &all[own + 4..next];
                let comment = options.windows(3).find_map(|three| match three {
                    [
                        Token::Text("comment", _),
                        Token::Sign("=>"),
                        Token::Text(words, at),
                    ] => Some(((*words).to_owned(), place(*at))),
                    _ => None,
                });
                let table = Held {
                    name,
                    named: *named,
                    start: *start,
                    comment,
                };
                if let Some([Token::Variable(variable, _), Token::Sign("=")]) =
                    own.checked_sub(2).map(|from| &all[from..own])
                {
                    held.insert(variable, table.clone());
                }
                chain(schema, (&all, next), &table, (text, &place));
            }
            [Token::Variable(variable, _), Token::Sign("->"), ..] => {
                if let Some(table) = held.get(variable).cloned() {
                    chain(schema, (&all, own + 1), &table, (text, &place));
                }
            }
            [Token::Variable(variable, _), Token::Sign("="), ..] => {
                held.remove(variable);
            }
            [Token::Text(own, start), ..] if sql::makes_tables(own) => {
                let first = line_at(text, *start);
                schema.read_at(own, &|line, _| Some(Place::line(path, first + line)));
            }
            _ => {}
        }
    }
}

/// The calls on a table of Phinx from `->` at `at`. `save` can also change a
/// table that exists: it gives no place.
fn chain(
    schema: &mut Schema,
    (all, mut at): (&[Token<'_>], usize),
    table: &Held<'_>,
    (text, place): (&str, &dyn Fn(usize) -> Place),
) {
    while matches!(all.get(at), Some(Token::Sign("->"))) {
        let Some((method, open, next)) = call(all, at + 1) else {
            return;
        };
        match (method, all.get(open + 1)) {
            ("create", _) => {
                let above = sql::comment_above(text, table.start);
                schema.make(table.name, place(table.named), above);
                if let Some((words, place)) = &table.comment {
                    schema.comment(table.name, words, place.clone());
                }
            }
            ("drop", _) => schema.drop(table.name),
            ("rename" | "renameTable", Some(Token::Text(to, _))) => schema.rename(table.name, to),
            _ => {}
        }
        at = next;
    }
}

/// The method at `at`, its `(` and the place after its `)`.
fn call<'t>(all: &[Token<'t>], at: usize) -> Option<(&'t str, usize, usize)> {
    match all.get(at..at + 2)? {
        [Token::Word(name, _), Token::Sign("(")] => Some((name, at + 1, after(all, at + 1))),
        _ => None,
    }
}

/// The place after the `)` of the `(` at `open`.
fn after(all: &[Token<'_>], open: usize) -> usize {
    let mut depth = 0_usize;
    for (at, token) in all.iter().enumerate().skip(open) {
        match token {
            Token::Sign("(") => depth += 1,
            Token::Sign(")") => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
    }
    all.len()
}

/// True when the text at `at` is a whole argument: `'a_' . $b` is no name.
fn is_only(all: &[Token<'_>], at: usize) -> bool {
    matches!(all.get(at + 1), Some(Token::Sign("," | ")")))
}

/// The second argument of a call, when it is a text.
fn second<'t>(all: &[Token<'t>], open: usize) -> Option<&'t str> {
    match all.get(open + 1..open + 5)? {
        [
            Token::Text(..),
            Token::Sign(","),
            Token::Text(to, _),
            Token::Sign("," | ")"),
        ] => Some(to),
        _ => None,
    }
}

/// `$table->comment('…')` of Laravel: the comment of the table. One on a
/// column has a call between.
fn comment_of<'t>(inside: &[Token<'t>]) -> Option<(&'t str, usize)> {
    inside.windows(5).find_map(|five| match five {
        [
            Token::Variable(..),
            Token::Sign("->"),
            Token::Word("comment", _),
            Token::Sign("("),
            Token::Text(words, start),
        ] => Some((*words, *start)),
        _ => None,
    })
}

#[cfg(test)]
mod tests;
