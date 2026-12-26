---
type: Spec
title: "ikarita v0 spec — the smaller example repositories"
description: "Lists the smaller example repositories of ikarita v0: one for each case of a reader, of a pattern and of the places, each with what it proves."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T18:27:05+09:00" }
---

This file lists the smaller example repositories of v0, each with what it
proves. Together with `example-shop` and `example-fleet` in
[Example repositories](/spec/03b-example-repositories.md), it is the
complete list of the example repositories of v0 (D77), with
[The example repository example-shop](/spec/03f-example-shop.md). The form of an
example and the way that the tests compare it are in
[Example repositories](/spec/03b-example-repositories.md).

A reader file names the examples that it needs by the names of this list.
A reader file that needs a new case adds it here. No case has two names.

# Names

Each case below has its own small example. The name starts with the
reader (`rust`, `go`, `wrangler`, `js`), with `mixed` for more than one reader,
with `places` for a case of the places of the boxes and the lines, with
`change` for a case of the change data, or with `committed-map` for a case
of the committed map. The
example of a pattern is `<reader>-pattern-<identifier>` (D79), and each
pattern of v0 has one (D106).

# The Rust reader

| Example | What it proves |
| --- | --- |
| `rust-one-crate` | A repository with one crate (one package as its own root, with `src/lib.rs` and `src/main.rs`): level 1 has one code part. |
| `rust-lib-and-bins` | The crate `shop-cli`: `src/lib.rs` has `mod args; mod cli; mod plan;`, `src/main.rs` has `mod cli; mod commands;`, and `src/bin/shop-migrate.rs` has `mod plan;`. It gives `module:shop-cli::args`, `module:shop-cli::commands`, one part `module:shop-cli::cli` (the file `src/cli.rs` in common), `module:shop-cli::plan`, and `module:shop-cli~shop-migrate::plan` (a library and a binary with the same module name and different files). |
| `rust-bin-only` | Two crates with binaries and no library: in one, the main target is the `bin` target with `src/main.rs`; in the other (no `src/main.rs`), the first `bin` target in byte order of `name`. |
| `rust-module-files` | `x.rs`, `x/mod.rs`, both of them (`x.rs` wins), a file that no `mod` reaches (it belongs to the part with the deepest folder), a module with no file (the entry `Rust modules with no file`), a loop by `#[path]`. |
| `rust-inline-module` | `mod x { mod y { … } }` with its `span`, `mod admin { mod users; }` (a module inside a module written inside a file), a module with `#[path]`, and a module name with `r#`. |
| `rust-cfg-modules` | Two `mod imp;` with `cfg` and `#[path]`: one part with two files. |
| `rust-tests-not-parts` | `#[cfg(test)] mod tests`, `#[cfg(all(test, unix))]`, a module `tests` with no `cfg` (a normal module), `tests/`, `examples/`, `benches/`, `build.rs`: no parts, files in `notOwned`. |
| `rust-workspace` | A virtual manifest with a glob in `members`, an excluded package (a second workspace), a package that its workspace does not include (the entry `Cargo packages under a workspace that does not include them`), a package in `examples/`, a test-only package, a `Cargo.toml` in `target/` and in `vendor/` (skipped); path, workspace, renamed, optional, target-specific, dev and build dependencies. |
| `rust-package-copies` | Copies of published crates in `reference/deps/`, members of the workspace through the path dependencies of the crate `shop-app`: one copy with the comment line of `cargo package` and its own member in `examples/`, one with only `Cargo.toml.orig` and its own member `fuzz/`. No part from a copy or inside it, no relation to a copy, no part owns their files, one entry `copies of published crates` for each copy. The first comment block of `shop-app` has no such line (the line in a later comment and in a string value does not count): it stays a crate. |
| `rust-same-package-name` | Two workspaces with a crate `xtask` each: the `@<folder>` keys. |
| `rust-outputs` | One crate for each output and for each pair of outputs of the Rust reader. |
| `rust-uses` | `use` lines and paths: `crate`, `self`, `super`, crate names with `-` and `_` and a rename, groups, globs, `as`, `pub use`, paths in types and expressions, a path in a macro call, edition 2015 with `extern crate`; the deepest part, an item that stops at its module, several facts for one pair, no relation to a containing part. |
| `rust-descriptions` | The first sentence: an abbreviation, a code span, a heading, an empty first line, a link, no end sign; each doc comment form, also block comments; `///` on a `mod` item; `include_str!`; a missing description; a crate with and with no `description` in `Cargo.toml`. |
| `rust-syntax-error` | A file with a syntax error that declares modules: the token scan finds them, the entry `files with a syntax error`, the other facts stay. A file with a bracket that is not closed: no module from it. |
| `rust-broken-manifest` | A `Cargo.toml` with a syntax error, the only one: a map with no part, and the entry with the file and the line (D986). |

# The Rust patterns

| Example | What it proves |
| --- | --- |
| `rust-pattern-axum-route` | The pattern `axum-route`: routes, several methods, `.nest` with a literal router and with a function, a path that is not a string literal. |
| `rust-pattern-worker-event` | The pattern `worker-event`: `#[event]` handlers, binding names as string literals and in a string constant; its `worker::Router` routes (`worker-router`) stay on the crate (a local function and a closure). |
| `rust-pattern-worker-router` | The pattern `worker-router` (D364, D365): routes with `_async` and `on_async`, a handler path to a module and through a `use` alias (the module owns the route), a closure and a local function (the crate owns it), a path in a constant (the entry), a router passed to a function (the fixed entry), and the dashed line from a website served by the Worker to the module of the handler. |
| `rust-binary-uses-library` | A crate with a library and two binaries (D366, D367): `binary:src/main.rs` with lines to two modules of the library and to its own module `args`, no line for a path to the root of the library; `binary:src/bin/repair.rs` with no `//!`; the pages `binary-tool.md` and `binary-repair.md`. |
| `rust-binding-constants` | Binding names in string constants (D363): a `const` and a `static` of the module, `&CONST`, a `use` alias, `super::`; the entry for two `cfg` texts, `concat!`, a local `let` and a re-export. |
| `rust-pattern-rmcp-tool` | The pattern `rmcp-tool`: `#[tool]` with and with no `name`. |
| `rust-pattern-clap-command` | The pattern `clap-command`: a root with no subcommands, nested subcommands, `name`, `rename_all`, `flatten`, `skip`, an optional subcommand, an enum in a different file. |
| `rust-pattern-tauri-command` | The pattern `tauri-command`: `#[tauri::command]`, and `#[command]` after `use tauri::command`. |
| `rust-pattern-askama-template` | The pattern `askama-template`: templates with `path`, and one with `source`. |

# The Go reader

| Example | What it proves |
| --- | --- |
| `go-root-module` | `go.mod` in the root folder: `go-module:.`, its label from the module path, the root package `go-package:.` with label `.`. |
| `go-nested-modules` | A Go module inside the folder of a different Go module; the ownership of the files. |
| `go-test-only-package` | A folder with only `_test.go` files, and an external test package (`package x_test`): no parts, their files in `notOwned`, their imports no relation. |
| `go-descriptions` | A package doc comment, a missing one, a Go module with and with no root package (D112); doc comments in two files, a `//go:build` line with and with no blank line after it, a `//go:generate` line inside the comment, a `/* */` comment, a `// Package x` line. |
| `go-broken-manifest` | An invalid `go.mod`, the only one: a map with no part, and the entry with the file and the line (D1010). |
| `go-build-constraints` | `x_darwin.go` (an own file of its package, no relation from it), a folder with only `x_darwin.go` (no part, the entry `Go code that build constraints exclude for linux/amd64` with its place), a cgo file (a built file, in `CgoFiles`), a folder with only a cgo file (a part), a `//go:build ignore` file, `x_darwin_test.go` (not owned), a folder `sp ace/` that `go` refuses as a package (the entry `Go folders that go refuses as packages` with its place, and not the entry of build constraints). |
| `go-skipped-folders` | `vendor/`, `testdata/`, `node_modules/`, `target/`, `.hidden/` and `_examples/`, each with a `go.mod` or a Go file: no parts; no part owns the files of the five first folders, and the files of `_examples/` belong to a part by the folder rule. |
| `go-imports` | An import inside the Go module, an import of a second Go module of the repository with a `go.work` and no `require` (the runner sets `GOWORK=off`, so the tool ignores the `go.work`: `go` does not resolve the import, and the reader gives the relation by the module path, as [The Go reader: descriptions, relations and tags](/spec/05b-go-content.md) says), the standard library, a third-party module that is not in the module cache, blank, dot and alias imports, `import "C"`, test imports, an external test package, one file with two imports of one package (one fact), two `go.mod` with the same module path (ambiguous: the entry `Go imports of a path that two Go modules of the repository give`). |
| `go-newer-version` | A `go.mod` that asks for `go 1.999.0`: the packages come from the files, with `x_linux.go` built, `x_windows.go` of another system and a test file. |
| `go-syntax-error` | A syntax error after the imports, in the imports, in the package clause, and a file that is not UTF-8: the entry `files with a syntax error`, the package stays a part. |
| `go-two-package-names` | A folder with `package alpha` and `package beta`: one part, and the entry `Go files with a second package name in one folder`. |
| `go-module-no-packages` | A `go.mod` with no Go file: a Go module with no part inside. |
| `go-tags` | An import of each entry of the list of tags, also with a major version and a sub-package (`chi/v5/middleware`). |

# The Go patterns

| Example | What it proves |
| --- | --- |
| `go-pattern-net-http-route` | The pattern `net-http-route`: `http.HandleFunc` and `http.Handle`; a mux as a parameter, from `http.NewServeMux`, from `&http.ServeMux{}` and from a function of the package; `http.DefaultServeMux`; a method as written (`get /x` gives `get`), a host, no method (`ANY`); a path of a constant; one with no `/` (the entry); a mux from a map. |
| `go-pattern-chi-route` | The pattern `chi-route`: `Get` to `Trace`; `Method` and `MethodFunc` with a method in lowercase; `Handle` with and with no method; `Route` and `Mount` prefixes, nested; `Group`; `With`; a `/` under a prefix; a pattern that is not a string literal or that does not start with `/` (the entry); `Mount` of a router from a function (its prefix). |
| `go-pattern-cobra-command` | The pattern `cobra-command`: a package-level `var`, a constructor, a local name; `AddCommand` with several children; a child that cannot be resolved (the entry); a command with no `Use` (the entry); a parent with no `Run` (not an entry point) and one with `Run`; a command added to two parents; a loop; a command of a different Go package (a root of its own). |
| `go-request-workshop` | The path of a request ([33e](/spec/33e-request-map-go.md)): four programs with chi, Gin, `net/http`, gorilla/mux and Echo; SQL texts, the code of sqlc, GORM, `html/template` and templ; `expected/request.txt` by hand. |
| `go-root-package` | A Go app with its code beside `go.mod` (33e): the box `other files`, a served folder whose path is a setting and a constant of another file, templates with `.tmpl`, and folders with no part. |

# The Wrangler reader

| Example | What it proves |
| --- | --- |
| `wrangler-all-kinds` | One TOML file with one entry of each kind: a D1 database, an R2 bucket, a KV namespace, a queue with a producer and a consumer, and a Durable Object. |
| `wrangler-same-resource` | Two Wrangler files (one TOML, one JSONC) that bind the same D1 database with two binding names: one part. |
| `wrangler-environments` | A different database name in an environment; a resource declared only in environments; an environment with no entries of a kind (no inheritance). |
| `wrangler-broken-file` | A TOML file that does not parse, the only one: a map with no part, and the entry with the file and the line (D1011). |
| `wrangler-file-preference` | `wrangler.json`, `wrangler.jsonc` and `wrangler.toml` in one folder: only `wrangler.json` is read, and one entry for each of the two others; a `wrangler.json` with comments and a trailing comma; a byte order mark; CR LF lines. |
| `wrangler-skipped-folders` | Wrangler files in `examples/`, `node_modules/`, `.wrangler/` and `tests/`: no parts. `workers/main/wrangler.toml` is there so that a map exists (else `nothing-to-map`). |
| `wrangler-wrong-type` | A `binding` that is a number: the same. |
| `wrangler-duplicate-binding` | Two D1 entries with the binding `DB` in one scope: the same. |
| `wrangler-env-cross` | The environment of Worker A uses the top-level database of Worker B; a queue consumer of the name of an environment. |
| `wrangler-kv-identity` | The same KV `id` with two binding names (one part); two `id`s with one binding name in two Workers (`@<folder>`); a KV entry with no `id`. |
| `wrangler-durable-objects` | A `script_name` that a Wrangler file of the tree has (also the name of an environment), one that no file has, and the same `class_name` in two Workers. |
| `wrangler-missing-names` | A D1 entry with no `database_name`, an R2 entry with no `bucket_name`, and a named D1 database whose name is the binding name of the first (the qualifier). |
| `wrangler-not-read` | Each key of "What the reader does not read" of [The Wrangler reader](/spec/06a-wrangler-reader.md), at the top level and in an environment. |
| `wrangler-worker-main` | The Worker of a Wrangler file is the App of its `main` (D361): the root file of `crates/app-worker` (issue #7), a file in `deploy/admin/` for `crates/admin-worker` (case E), `crates/b/wrangler.toml` and the library `crates/lib` that only `b` uses (case D), and `tools/wrangler.toml` with no `main` (no line to `d1:loose`). |

# The TypeScript and JavaScript reader

From `0.1.0-alpha.5`. [The examples](/spec/19e-js-examples.md) gives the
files and the expected facts of each one.

| Example | What it proves |
| --- | --- |
| `js-one-package` | A Vite website in the root folder: its word, output, tags, page and description. |
| `js-workspace` | Packages of a workspace, a package outside the list, a root that only holds tools, names and `exports`, `outDir`. |
| `js-root-with-nothing-left` | A root package with dependencies, but with only scripts: no box. |
| `js-plain-website` | A website with no `package.json`; templates and `docs/` are no website; a loose file. |
| `js-program-no-package` | A program with no `package.json`. |
| `js-worker-no-package` | A Worker and a served website with only a Wrangler file. |
| `js-left-out` | Each reason to leave a file out, and a file that an import brings back. |
| `js-one-time-helper` | Code that only a script reaches. |
| `js-folders` | Folders, the index file, a folder with only one folder, names of routes, files that are not code. |
| `js-descriptions` | The file comment, in each form. |
| `js-imports` | Each form of an import, and each import that gives an entry. |
| `js-tsconfig-paths` | `paths`, `baseUrl`, `extends`, `references`, a loop. |
| `js-package-names` | Names of packages, sub-paths, `imports`, two packages with one name. |
| `js-read-in-part` | Valid code that the grammar does not know, broken code, Flow, a file that is not UTF-8. |
| `js-hostile-configuration` | Configuration that cannot be read, or that names a path outside the repository. |
| `js-component-files` | Vue, Svelte and Astro files: named, not read. |
| `js-words` | Each word and each output. |

# More than one reader

| Example | What it proves |
| --- | --- |
| `mixed-root-folder` | `Cargo.toml` and `go.mod` in the same root folder: the order of ownership of the files. A file of the root folder that no part claims, and `src/notes.txt` (in no module folder), belong to `go-package:.`: a Go package comes before a crate in the same folder ([The content of a part](/spec/02b-part-content.md)). |
| `mixed-binding-join` | The Workers `workers/a` and `workers/b` each bind `DB`, to `d1:db-a` and to `d1:db-b`; a library that only `workers/a` uses (`d1:db-a` only); a library that both use (both); a crate that no Worker uses (both: all candidates); a binding `NOT_BOUND` with no data store (no relation, and the entry `binding names with no data store in a Wrangler file`). It tests the join by folder of [The core](/spec/07a-core-map.md). |

From `0.1.0-alpha.5`, with the files in
[the examples](/spec/19e-js-examples.md):

| Example | What it proves |
| --- | --- |
| `mixed-tools-only` | A Rust repository with a `package.json` for a linter: no new box. |
| `mixed-worker-website` | The line from a Worker in Rust to its website, through a build folder. |
| `mixed-worker-website-cases` | Each other case of [the served website](/spec/19d-served-website.md). |
| `content-go`, `content-rust`, `content-worker` | The content folders and the static folders of Go, of Rust and of a Worker ([28b](/spec/28b-content-and-static-work.md)). |
| `mixed-same-folder` | A crate and a package in one folder. |

# The places

Each example is one Cargo workspace with library crates only, so that only
the case of the places changes. An example of a removed part or line is a
pair: `<name>-before` is the same repository at an earlier time, and the
test compares the map of `<name>` with the map of `<name>-before`, as for
`example-shop-before` (see "Tests" in
[The places: lines](/spec/08b-places-lines.md)).

| Example | What it proves |
| --- | --- |
| `places-one-box` | One crate with no modules: a level with one box and no line. |
| `places-cycle` | One crate with two modules that use each other by `use` lines (Cargo refuses a cycle of crates): a cycle in a level. |
| `places-wide-rank` | Eight crates that use nothing: a level with more than 6 parts of one rank. |
| `places-open-no-outside` | A crate with modules, and no relation between them and a part outside the crate: an open part with no outside part. |
| `places-six-outside` | A crate `core` with modules, and six other crates that each use a module of `core`: an open part with 6 outside parts of the band `uses-level`. |
| `places-removed-part`, `places-removed-part-before` | The before example has one more crate: a removed part. |
| `places-removed-line`, `places-removed-line-before` | The before example has a Cargo dependency between two crates that the other example does not have: a removed line between two parts of now. |

# The change

A pair, as for the places: `change-cases-before` and `change-cases`. Each
case of [The core: the change](/spec/07c-core-change.md) that
`example-shop-before` and `example-shop` do not cover is here, because a
change of `example-shop` would change the expected places of its level 1.

| Example | What it proves |
| --- | --- |
| `change-cases`, `change-cases-before` | A Cargo workspace with a Worker crate `app` (its Wrangler file binds `DB` and, only before, the KV namespace `SESSIONS`), a library `data` whose module `cache` writes `SESSIONS` in both (now: a removed data store whose binding is still written: the line is removed, `cache` gets "may be affected", and now has the entry `binding names with no data store in a Wrangler file`); a module `jobs` with no parts inside before and one module inside now (a new level: each line of it is new); three blank lines added above a module written inside a file (the module is not changed; the module that holds the file is changed); a route that `app` has before and not now, and one that it has now and not before (an entry point removed and one new, on a part of both); a page added to a part of both; the crate `legacy` with the module `export`, only before (each part inside a removed part is removed); the crate `notes` with the module `draft`, only now (each part inside a new part is new, and a new part has no `changedInside`); the Go module `tools` with the package `tools/a/b/c` in both, and only now a `go.mod` in `tools/a/b` (a part that moved to a different level: it is changed, and its box on its old level is removed). |

# The committed map

These cases of [The committed map](/spec/09a-committed-map.md) need their
own example.

| Example | What it proves |
| --- | --- |
| `committed-map-names` | The path rule and the identifiers of [The committed map](/spec/09a-committed-map.md), with the parts of the next section. |
| `committed-map-descriptions` | The quote: headings at each level, a setext heading, a fence with hidden `#` lines, a fence that is not closed, `<!--` that is not closed, `<pre>`, a `---` line, a Go code block with a tab; a first sentence with `"`, `\`, `:`, `#` and a backtick for the YAML string; a crate with both texts. |
| `committed-map-limit` | A level with exactly 10 boxes, 20 lines and 5 boxes in one rank (drawn); the same plus one box, one line, or one box in a rank (not drawn); a part with 5 and with 6 parts that use it. `example-fleet` proves the large case (31 parts, 140 relations). |
| `committed-map-safety` | A `repo/docs/ikarita/` that exists before the run: an old page of ikarita (deleted), a foreign file (kept, a warning, `check` reports `foreign`), a folder that becomes empty (removed), a left `.ikarita-*.tmp` (deleted). The example needs `expected/messages.txt` with the warnings. Its test procedure is in [The committed map: tests](/spec/09e-committed-map-tests.md). |
| `committed-map-safety-path` | A `repo/docs/ikarita/` with a foreign file at the path of a page: an error, and nothing written. The test procedure is the one of `committed-map-safety`. |

## The parts of committed-map-names

`repo/` holds the code that gives exactly these stable names, and no
other part:

| Stable names | The code that gives them |
| --- | --- |
| `crate:xtask@.` | The root `Cargo.toml`: the package `xtask` (`src/main.rs`), with `[workspace]`, `members = ["crates/*"]` and `exclude = ["tools/release", "tools/my tools"]`. |
| `crate:xtask@tools/release`, `module:xtask@tools/release::cli` | `tools/release/Cargo.toml`: the package `xtask` with an empty `[workspace]` table; `src/main.rs` has `mod cli;` (`src/cli.rs`). |
| `crate:xtask@tools/my tools` | `tools/my tools/Cargo.toml`: the package `xtask` with an empty `[workspace]` table; `src/main.rs` only. A folder name with a space. |
| `crate:shop-api` and its modules | `crates/shop-api/src/lib.rs` has only modules written inside the file, each `mod <name> {}`: `Cart`, `cart`, `con`, `prn`, `aux`, `nul`, `com0` to `com9`, `lpt0` to `lpt9`, `café`, one name of 120 times `x`, `index` (with `mod log {}` inside it), `log`, `Index` and `LOG`. So the stable names are `module:shop-api::Cart`, `module:shop-api::cart`, `module:shop-api::con`, and so on: 33 modules. Modules written inside a file need no file with a name that a system refuses or that differs only in case. |
| `crate:shop-cli`, `module:shop-cli::plan`, `module:shop-cli~shop-migrate::plan` | `crates/shop-cli/Cargo.toml` has `autobins = false` and one `[[bin]]` with `name = "shop-migrate"` and `path = "src/bin/shop-migrate.rs"`. `src/lib.rs` has `mod plan;` (`src/plan.rs`); `src/bin/shop-migrate.rs` has `mod plan;` (`src/bin/plan.rs`). |
| `go-module:.`, `go-package:.`, `go-package:api.v2` | The root `go.mod` (`module example.com/names`), a root package (`names.go`, with a package doc comment) and the package in the folder `api.v2`. |
| `go-module:tools/sync`, `go-package:tools/sync`, `go-package:tools/sync/internal/supplier`, `go-package:tools/sync/cmd/shop-sync` | `tools/sync/go.mod`, a root package and the two packages. |
| `go-module:tools-sync`, `go-package:tools-sync` | `tools-sync/go.mod` and a root package. |
| `kv:CACHE`, `durable-object:Cart@crates/shop-api` | `crates/shop-api/wrangler.toml` (Worker `shop-api`): a KV namespace with the binding `CACHE`, and a Durable Object binding `CARTS` of the class `Cart` with no `script_name`. |
| `durable-object:Cart@shop-billing` | `workers/front/wrangler.toml` (Worker `front`, no crate): a Durable Object binding `CARTS` of the class `Cart` with `script_name = "shop-billing"`, a Worker that is not in the repository. So two data stores have the label `Cart`, and each takes a qualifier. |

A Go folder name with a space is not in the example: `go` refuses such an
import path. The space is in the folder of a crate.

# A missing command

A missing command is not an example repository: a test runs the tool with
a `PATH` that has no `cargo` (or no `go`) on `example-shop`, and checks the
message and that no map was made. A `go` directive newer than the
installed `go` is not an example either: the message names the installed
version, so the expected text would depend on the computer.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D77 | The introduction |
| D79 | Names; The Rust patterns; The Go patterns |
| D106 | The Rust patterns; The Go patterns |
| D112 | The Go reader (`go-descriptions`) |

# Related

- [Example repositories](/spec/03b-example-repositories.md)
- [The patterns](/spec/03c-patterns.md)
- [The Rust reader: files, manifests, crates and tags](/spec/04a-rust-reader.md)
- [The Go reader: patterns](/spec/05c-go-patterns.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [The examples of the TypeScript and JavaScript reader](/spec/19e-js-examples.md)
- [The core](/spec/07a-core-map.md)
- [The places: rows](/spec/08a-places-rows.md)
- [The places: lines](/spec/08b-places-lines.md)
- [The committed map](/spec/09a-committed-map.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
