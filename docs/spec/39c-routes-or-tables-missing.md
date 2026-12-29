---
type: Spec
title: "ikarita spec 39c — my routes or my tables are not there: the true reasons"
description: "Each reason for a route or a table that is not on the map, tried by hand in a copy of an example repository, with the place where the tool says the reason today, and the ten cases where it says nothing. The material for the first text of 0.1.0-alpha.57; the text is not written."
tags: [ikarita, spec, site, docs, request, tables]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T02:12:39+09:00" }
---

The first open question of [39b](/spec/39b-your-stack.md) is `My routes or my tables are not there. What
do I do?`. This file has what is true, not the words for the person. Each row was tried on
2026-12-29: a change in a copy of an example, then `ikarita map` and `ikarita open`.

# Where a person looks today

1. **The first page of the map**, `docs/ikarita/README.md`, "What the map did not look for". It has the most:
   the reason, with the file and the line when there is one place. With no committed map, `ikarita map`
   writes it. **The interactive page does not lead to it.**
2. **The card of a file**, "Not looked for here": the same reasons, only the ones with a place.
3. **The card of an address**, "The way of this address": `The map finds no table. Perhaps it uses some.`, and
   the list "What the map does not follow".
4. `ikarita map` and `ikarita check` print no line about a reason, for any case of the tables below.

# The routes

| The reason | Example | What the tool says, and where |
| --- | --- | --- |
| The map does not follow the framework | Express, Symfony, Django | First page: `the path of a request through the code`. Symfony and Django have their routes on the cards; Express has none, and no line names Express |
| A package adds the routes | `Auth::routes()`, `devise_for` | First page and card, with the line: `routes that a package adds`, `routes that a gem adds with a method` |
| **A package adds them with classes** | Filament | **Nothing** |
| The path is not a fixed text | `Route::get($p, …)`, `HandleFunc(os.Getenv("P"), …)` | First page and card, with the line |
| No code loads the route file | `routes/extra.php` | First page, with the file. Not on a card |
| A form of the router that the map does not read | utoipa-axum, `.typed_get` | First page; the picture says `more are not read`; `Addresses to check` says it too |
| **A macro makes the route** | `my_routes!(…)` | Only the line of each Rust map, `Rust code inside macro calls`, with no place |
| Next.js: the file gives its methods from another file | `export * from …` | First page and card, with the file |
| **Next.js: a rewrite makes the address** | `rewrites()` | **Nothing** |
| The file has a syntax error | an open `(` | First page and card, with the file. The routes that the reader could still read stay |
| The code is a test or an example | `examples/tiny.rs` | Only the line of each map, `tests, examples, benchmarks and build scripts` |
| Go: a build constraint | `extra_windows.go` | Only the line of each Go map, with no file when the package has other files |
| The crate is not a member of the workspace | `extra/Cargo.toml` | First page and card, with the file |
| **Go or Rust code with no manifest** in a folder above it | a `.go` file with no `go.mod`, a `.rs` file with no `Cargo.toml` | **Nothing**, when the repository has an app that is read. With none, `ikarita map` stops and names the manifests |
| Python, PHP, Ruby or JavaScript outside a project | `svc/main.py` in a repository in Rust | First page: for example `Python files outside a Python project`. A Python file in a folder of scripts, such as `tools/`, has only the line `tests, examples, benchmarks and build scripts` |
| The language is not read | Java | The first page and the page of the map: `not read: Java 1 file` |
| **git ignores the file** | `routes/api.php` in `.gitignore` | **Nothing** |
| **The app is in a submodule** | `git submodule add` | **Nothing** |

These are not reasons, so the text must not name them: a route with its code in the route file, a
file that is not committed yet, and `src/app/` of Next.js. All of them are on the map.

# The tables

| The reason | Example | What the tool says, and where |
| --- | --- | --- |
| The map does not follow the framework | Django, Symfony | First page: `the tables of a database, and the code that reads or writes them` |
| The library writes the queries | Diesel; ent | First page: `tables of Diesel and SeaORM`, `tables that Go code uses through ent`. Axum: the card of the address names the library |
| Next.js with another library | TypeORM, Supabase | First page: `tables of a Next.js app that do not come from Prisma or Drizzle`. The card: `The map finds no table. Perhaps it uses some.` It does not name TypeORM. It names the call of Supabase |
| The name is not a fixed text | `format!("SELECT * FROM {t}")` | First page and card of the file, with the line. The card of the address: `The map cannot name the table of 1 query.`, with the line |
| **No `CREATE TABLE` for this table** (Axum, Go), and the repository has some for other tables | a table of another team | Axum: only one line of the list "What the map does not follow", on each card. **It does not name the table or the query.** Go drops the name in the same way in its code; I did not try it |
| No `CREATE TABLE` at all (Axum, Go) | the migrations are in another repository | This is not a reason: the map shows the tables, as approximate |
| Only a job or a command uses it | a job each night | First page, from `0.1.0-alpha.57`. It does not name the table |
| **Rails: no `db/schema.rb`, and no name in the model** | the schema is not committed | **Nothing**: the box of the models has no number of tables |
| Next.js: the database is in another package | a monorepo | The card: `The map finds no table. Perhaps it uses some.`, and the file of the package. It does not say that this package has the tables |
| Laravel: the models are directly in `app/` | an old app | The way of the address has its tables. Only the box of the models is not there, and no line says why |

`sqlx::query_file!` is not a reason: the map reads the file.

# Where the tool gives no reason

In the order of the number of people that I expect, which is not measured:

1. git ignores the file, or the app is in a submodule.
2. Go and Rust code with no manifest. The other languages have a line for it, with the file.
3. Filament, and other packages that add routes with classes.
4. A Rails app with no schema.
5. A table with no `CREATE TABLE` in an Axum or a Go app that has other ones: the reader sees the name in the SQL text and leaves it
   out with no word.
6. Next.js: `rewrites`, `redirects` and a custom server.
7. A route from a macro: the map does not give the line.
8. Express, Hono, Fastify and NestJS: no line names the framework.
9. Next.js: the database in another package, and a library such as TypeORM, have no name on the card.
10. Laravel with the models directly in `app/`: no box, with no word about it.

**From `0.1.0-alpha.57`, 1, 2, 4 and 5 have a line or a note.** The tables above are from before it.

A text can help for each of them, because the person can check it in a minute. The lead chose a line of the
map for 1, 2, 4 and 5 ([39d](/spec/39d-nothing-silent.md)), and only the text for the others. The owner has not confirmed it.

# What the text of `0.1.0-alpha.57` can say

The order of the steps, not the words:

1. Is the framework in the [table](/spec/39b-your-stack.md)? If not, the map cannot have the path of a request.
2. Open the first page of the map, and read "What the map did not look for". A line with a file is the answer.
3. Is the file in git? `git ls-files <file>` must print it.
4. Does the code have its manifest, and is it in the workspace?
5. For a table: open the card of an address that uses it, and read the last lines.
6. Else, it is a fault of the tool: how to report it.
