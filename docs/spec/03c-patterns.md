---
type: Spec
title: "ikarita v0 spec — the patterns"
description: "Specifies what a pattern is, what it receives and gives back, when a reader runs it, the identifiers of the patterns of v0, and how a contributor adds a pattern."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T07:56:39+09:00" }
---

This file specifies the boundary of a pattern: what a pattern receives,
what it gives back, and when a reader runs it. It also gives the
identifiers of the patterns of v0 and the steps to add a pattern.

This file does not specify the rules of each pattern (see the reader
files) or the boundary of a reader (see
[The reader boundary](/spec/03a-reader-boundary.md)). The shapes
`EntryPoint` and `Page` are in
[The content of a part](/spec/02b-part-content.md).

# Patterns

A pattern is a small unit inside a reader that finds the entry points or
the pages of one framework (D79).

```text
Pattern
  id() -> string                  // for example "axum-route"
  gives() -> InterfaceType | "page"
  library() -> string | null      // the library that turns the pattern on
  find(unit: ParsedUnit, budget) -> { items: [{ label, place: Place }],
                                      entries: [NotLookedFor] }

ParsedUnit { files: [ParsedFile] }   // the Rust unit also holds the package name
ParsedFile { path: Path, syntax: the syntax tree of the file }
```

- A pattern does not get one file. It gets the parsed files of one
  **unit**: one crate for the Rust reader, one Go package for the Go
  reader. Some patterns need more than one file (the `clap-command`
  pattern and the `cobra-command` pattern).
- A pattern reads no other file and keeps no state between units.
- Each item that a pattern gives has a label and a place: the path of the
  file and the line. A pattern also gives the entries of `notLookedFor` of
  each case that it cannot read (the reader files list them). The Rust
  unit also holds the package name, the default name of a clap root.
- The reader adds the pattern identifier, and finds the owner: the deepest
  part that contains the code at that place (see
  [The content of a part](/spec/02b-part-content.md)).
- The label of each item has the form of its interface type (see
  [The content of a part](/spec/02b-part-content.md)).
- A reader runs a pattern only on a unit that uses its library: a crate
  with a normal Cargo dependency on it, or a Go package that imports it.
  The pattern `net-http-route` has no library and runs on each Go package.
- **The budget.** A pattern does at most this work on one unit: 20 000
  items, 2 MiB of label bytes (the labels that it makes, also the prefixes
  and the labels of parent commands), and 1 000 000 steps of its walks.
  This keeps the work linear on hostile code (a label can repeat a prefix,
  and a tree of commands can reach a command by many paths). When a
  pattern stops at its budget on a unit, the reader gives one entry of
  `notLookedFor`: `entries of <pattern> over the limit of the map`, with
  the identifier of the pattern, and the place of the unit (the root file
  of the main target of the crate, or the first file of the Go package in
  byte order; line null). So a reader of the map sees that the map is not
  complete there. Real code stays far below the budget.
- Each pattern has its own example repository (D79), with the name
  `<reader>-pattern-<identifier>`, for example `rust-pattern-axum-route`.
  [The smaller examples](/spec/03d-small-examples.md) lists them.

## The patterns of v0

The patterns of v0 (D106). The column "Gives" holds the machine value of
the interface type, or `page`:

| Identifier | Reader | Gives | Library |
| --- | --- | --- | --- |
| `axum-route` | `rust` | `rest` | `axum` |
| `worker-event` | `rust` | `worker` | `worker` |
| `worker-router` | `rust` | `rest` | `worker` (from `0.1.0-alpha.11`, D364) |
| `js-worker-handler` | `js` | `worker` | none (the `main` of a Wrangler file; from `0.1.0-alpha.7`, [21c](/spec/21c-jobs.md), D282) |
| `rmcp-tool` | `rust` | `mcp` | `rmcp` |
| `clap-command` | `rust` | `cli` | `clap` |
| `tauri-command` | `rust` | `desktop` | `tauri` |
| `askama-template` | `rust` | `page` | `askama` |
| `net-http-route` | `go` | `rest` | none (standard library) |
| `chi-route` | `go` | `rest` | `github.com/go-chi/chi`, or a path that starts with it and `/` |
| `gin-route` | `go` | `rest` | `github.com/gin-gonic/gin` ([33e](/spec/33e-request-map-go.md)) |
| `echo-route` | `go` | `rest` | `github.com/labstack/echo` ([33e](/spec/33e-request-map-go.md)) |
| `gorilla-mux-route` | `go` | `rest` | `github.com/gorilla/mux` ([33e](/spec/33e-request-map-go.md)) |
| `cobra-command` | `go` | `cli` | `github.com/spf13/cobra` |

From `0.1.0-alpha.8` the reader `js` has eight patterns of file names
([22c](/spec/22c-website-api-pages.md), D312). Their "library" is the
word of the App, and their unit is one App:

| Identifier | Reader | Gives | App word |
| --- | --- | --- | --- |
| `next-app-page`, `next-pages-page` | `js` | `page` | `Next.js app` |
| `next-app-route`, `next-pages-api` | `js` | `rest` | `Next.js app` |
| `astro-page` | `js` | `page` | `Astro website` |
| `astro-endpoint` | `js` | `rest` | `Astro website` |
| `sveltekit-page` | `js` | `page` | `SvelteKit app` |
| `sveltekit-endpoint` | `js` | `rest` | `SvelteKit app` |

The patterns of one framework share one example repository
(`js-pattern-next`, `js-pattern-astro`, `js-pattern-sveltekit`).

From Ruby release B ([27e](/spec/27e-ruby-rails-later.md), D415, D416)
the reader `ruby` has three patterns of a Rails app or engine. Their unit
is one App; they share the example `ruby-rails-routes`:

| Identifier | Reader | Gives | App word |
| --- | --- | --- | --- |
| `rails-route` | `ruby` | `rest` | `Rails app`, `Rails engine` (`config/routes.rb`) |
| `rails-mount` | `ruby` | `rest` | `Rails app` (a `mount` of an engine or a Rack app) |
| `rails-view` | `ruby` | `page` | `Rails app`, `Rails engine` (`app/views/`) |

From PHP release B ([31e](/spec/31e-php-routes-views.md), D576 to D579)
the reader `php` has patterns for its three frameworks. Their unit is one
App; they share the examples `php-laravel-routes`, `php-symfony-routes`,
`php-cakephp-routes` and `php-cakephp-colon-keys`:

| Identifier | Reader | Gives | App |
| --- | --- | --- | --- |
| `laravel-route`, `symfony-route`, `cakephp-route` | `php` | `rest` | an app of that framework, and a package for it |
| `laravel-view`, `inertia-page`, `symfony-template`, `cakephp-template` | `php` | `page` | the same |
| `laravel-command`, `symfony-command`, `cakephp-command` | `php` | `cli` | the same |

From Python release B ([32f](/spec/32f-python-routes-commands.md), D630 to
D634) the reader `python` has patterns for its frameworks. Their unit is one
App; they share the examples `python-fastapi-routes`, `python-flask-routes`,
`python-django-routes`, `python-commands` and `python-mcp-server`:

| Identifier | Reader | Gives | App |
| --- | --- | --- | --- |
| `fastapi-route`, `flask-route`, `django-route`, `drf-route` | `python` | `rest` | an App with code of that framework |
| `django-template`, `flask-template`, `fastapi-template`, `streamlit-page` | `python` | `page` | the same |
| `python-script`, `django-command`, `click-command`, `typer-command`, `flask-command` | `python` | `cli` | each Python App |
| `python-mcp-tool` | `python` | `mcp` | an App with an MCP server |

UTCP has no pattern in v0, and the map says so (D106). The reader files
give the exact rules of each pattern:
[The Rust reader: patterns](/spec/04d-rust-patterns.md) for the Rust
patterns, and [The Go reader: patterns](/spec/05c-go-patterns.md) for the
Go patterns.

## How a contributor adds a pattern

1. Write the pattern as one new unit inside the reader. Do not change the
   other code of the reader.
2. Add one line to the list of patterns of the reader.
3. Add an example repository `<reader>-pattern-<identifier>` with its
   expected result.
4. Add the pattern to the table of patterns in the reader file of the spec.
5. Run the tests. All examples must pass, the new one included.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D79 | Patterns; How a contributor adds a pattern |
| D106 | The patterns of v0 |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The content of a part](/spec/02b-part-content.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The Rust reader: patterns](/spec/04d-rust-patterns.md)
- [The Go reader: patterns](/spec/05c-go-patterns.md)
