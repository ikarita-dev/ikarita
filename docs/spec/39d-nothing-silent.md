---
type: Spec
title: "ikarita spec 39d — nothing goes away with no word: four lines for routes and tables that are missing"
description: "A draft for 0.1.0-alpha.57: a line for a git submodule, for Go and Rust code with no manifest, for a Rails app with no schema, and for a table with no CREATE TABLE in an Axum or a Go app. Files that git ignores get a note in the terminal and no line on the map, because the map must be the same on each computer. With the words, the conditions, the cost and the tests. No code."
tags: [ikarita, spec, core, request, tables]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T20:21:00+09:00" }
---

[39c](/spec/39c-routes-or-tables-missing.md) has ten cases where the map does not say why a route or a table is
missing. This draft is for its numbers 1, 2, 4 and 5. The lead chose them for `0.1.0-alpha.57`; the owner has
not confirmed it. The others get only a text. Nothing here is built.

It serves questions 1 and 4: a person must know what the map does not have, before they trust it.

# The one rule that decides the form

**The committed map comes only from what git has.** It must be the same on each computer and in CI, or
`ikarita check` fails. A file that git ignores is only on the computer of one person, and CI does not have it.
So **ignored files cannot be a line on the first page of the map.** They get a note in the terminal.
A submodule is in git, so it can have a line.

# The lines on the first page of the map

| The case | The line in "What the map did not look for" | Its place |
| --- | --- | --- |
| A git submodule | `the code of a git submodule, which is another repository` | each submodule, at most 5 |
| Go files with no `go.mod` in a folder above | `Go files outside a module` | one for each folder of the root: the first file |
| Rust files with no `Cargo.toml` in a folder above | `Rust files outside a Cargo package` | the same |
| A Rails app with models and no schema | `the tables of a Rails app with no db/schema.rb and no db/structure.sql` | the folder of the app |
| Axum or Go: SQL names a table that no `CREATE TABLE` makes, in a repository that has other ones | `the table visits, which no CREATE TABLE of the repository makes` | the first query, with its line; at most 10 tables |

- **With more than the limit**, the last line has the count: `12 more tables that no CREATE TABLE of the repository makes`.
- The form with one place for each folder of the root is the one that PHP, Ruby, Python and JavaScript have today.
- A line with a place also shows on the card of the part that owns the file, with no page code (D186).

## When a line must not come

- **Submodule:** only an entry of the index with the mode of a submodule. A repository that is only on the disk,
  and that git does not track, gives nothing.
- **Go and Rust:** not in a folder that the map skips (`testdata`, `vendor`, `target`, `node_modules`, a name that
  starts with `.`), and not a test or an example.
- **Rails:** not when a schema names at least one table, and not when the app has no model.
- **A table:** this is the one with a risk of false lines. SQL can name something that is no table of the app:
  a name of `WITH`, a table of the database itself (`pg_…`, `information_schema`, `sqlite_…`), the table of the
  migration tool (`_sqlx_migrations`, `schema_migrations`, `goose_db_version`), a view, or a function.
  None of them may give a line. When the reader is not sure that the text is a complete query, no line.
- A repository with **no** `CREATE TABLE` at all changes nothing: the map shows its tables today, as approximate.
- The name of a table goes into the line only when it has letters, digits, `_` and `.`. Else the line is
  `a table that no CREATE TABLE of the repository makes`.

# The note for ignored files

`ikarita map` and `ikarita open` say it in the terminal. `check`, the hooks and the page do not, and no name of an
ignored file goes into a file, a shared map or a comment.

```text
note: git ignores routes/api.php, so it is not on the map.
note: git ignores db/schema.rb and 2 more files with routes or tables, so they are not on the map.
```

**Only the files where a framework keeps its routes and tables:** `routes/*.php`, `config/routes.php`,
`config/routes.rb`, `config/routes/*.rb`, `db/schema.rb`, `db/structure.sql`, `schema.prisma`, `urls.py`, and
`route.ts` and `page.tsx` below `app/` (with their other endings).

I do not propose all ignored code files. I tried it: git gives each file of a folder
whose `.gitignore` has `*` and `!.gitignore`. So a Laravel app would name its compiled views (`storage/framework/views/*.php`),
its cache (`bootstrap/cache/*.php`) and often a helper file for the editor. A list of folders to leave out would
grow for each framework, and one wrong note at each `map` teaches the person to read none.

**A folder that git ignores completely** gives nothing, also when it holds an app. The tool cannot know cheaply if it
is a build folder.

# The cost

| Part | More work | Measured on 2026-12-29, the middle of 20 times |
| --- | --- | --- |
| Submodule | the option `--stage` in the call of git that lists the files today; no new process | 0.2 to 1.2 ms |
| Go and Rust | one pass over the list of paths, no file opened | not measured |
| Rails | none: the reader knows the schema already | |
| A table | none: the reader drops the name today, and it would keep it | |
| The ignored files | one more process of git, only in `map` and `open` | 79 ms with 10 447 files, 29 ms with 7 949, 17 ms with 3 335 |

- **The first picture:** no new work in the page. The lines add at most about 25 entries of 100 to 150 bytes.
  The note of the terminal must not hold the page: `open` asks git after the server answers.
- **Before the build and after it:** `ikarita map` and `ikarita open` in the largest repositories of the speed tests, 10
  times each. The limit is the one of the speed tests that exist. A slower `map` stops the work.

# What changes for a person who updates

- Only `docs/ikarita/README.md` changes, and only in a repository with one of the cases. The pages of the parts keep
  their text.
- The expected files of some examples change. They go in a commit of their own.
- The format of the map data stays 10.

# The tests

1. One example for each line, with the expected lines written by hand before the program runs.
2. For the table: one query for each false case of the list above, and none of them gives a line.
3. A submodule that is checked out and one that is not give the same map, and so do the working folder and the hook.
4. An ignored `routes/api.php` gives the note, and the map is the same with it and without it.
5. A shared map and the page of `open` do not have the name of an ignored file.

# A gap that this draft found and does not close

Python files in a folder such as `tools/` count as scripts. With no Python project, nothing on the map says it: only the
general line `tests, examples, benchmarks and build scripts`. I propose to leave it, and to say it in the text.

# Questions for the lead

1. Is the note in the terminal enough for ignored files? I see no other way that keeps the map the same on each computer.
2. Does the note need a way to turn it off? I propose no: it comes only for files with routes or tables, which are rare to ignore.
