---
type: Research
title: "What can be extracted from a Rust repository"
description: "Crates, targets and the crate graph come cheap and exact from cargo metadata; the module tree, use edges, items, docs and trait impls need rust-analyzer or nightly rustdoc JSON; call edges need rust-analyzer; entry points need syntax pattern matching."
x-ikarita-status: verified
tags: [archiframe, research, rust, extraction]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-11T15:44:07+09:00" }
---

# What can be extracted from a Rust repository

Question: which architecture facts can a tool get from a Rust repository with no
setup for each repository? The target repositories are Cargo workspaces, Axum
servers with Askama, Rust Cloudflare Workers, Tauri apps, clap CLIs, and MCP,
UTCP, REST and CLI interfaces.

Numbers in square brackets point to the "Sources" list. "Local check" means I
ran a read-only command on this machine (cargo 1.99.1, stable, aarch64-apple-darwin).

## Findings in brief

- **Layer 1, manifests (no build, milliseconds).** `cargo metadata` gives
  workspace members, packages, targets (lib, bins, tests, examples, build
  script), declared dependencies with kind, features, and the resolved crate
  graph. Its JSON has a version field and a written compatibility promise [1].
  Local check: 0.05 s with `--no-deps`, 0.11 s for a full resolve of a
  4-member workspace with 336 packages (offline, warm cache).
- **Layer 2, semantics (type-check cost, seconds to minutes).** The module
  tree, `use` relations, all items, doc comments and trait impls need name
  resolution. Two sources give this: rust-analyzer (as `ra_ap_*` libraries,
  or its SCIP index) and rustdoc JSON. **rustdoc JSON is still
  nightly-only** in December 2026. Local check: stable rustdoc 1.99.1 refuses
  `--output-format json` without `-Z unstable-options` [8][9]. The usual
  workaround is `RUSTC_BOOTSTRAP=1`, which `cargo-semver-checks` uses [26].
  Neither format is stable: rustdoc JSON is at `FORMAT_VERSION` 61 and
  changes often [11]; the `ra_ap_*` API is "explicitly unstable" [13].
- **Call relations.** No tool in the list gives a ready call graph for normal
  (std, async) Rust. rust-analyzer can compute it per function ("call
  hierarchy") [16], and SCIP occurrences plus enclosing ranges let a tool
  derive it [15][18]. Calls through traits, closures and `dyn` need inference.
  `cargo-call-stack` is for embedded ELF binaries only and needs nightly [23].
- **Entry points.** No tool extracts Axum routes, clap commands, MCP tools,
  Worker handlers or Tauri commands. All of them need pattern matching on the
  syntax tree (`syn` or tree-sitter). Most patterns are attribute or macro
  based and literal, so matching is reliable for the common case.
- **Cloudflare config.** `wrangler.toml` / `wrangler.jsonc` lists D1, R2, KV,
  queue, Durable Object and service bindings by name, plus cron triggers and
  routes. It is plain data, no build needed [29].

## 1. `cargo metadata` (Cargo built-in)

Facts it gives [1]:

- `workspace_members`, `workspace_default_members`, `workspace_root`.
- `packages[]`: name, version, id, `manifest_path`, edition, description,
  licence, repository, `features`, and package `metadata` tables.
- `targets[]` per package: `kind` (`lib`, `bin`, `test`, `bench`, `example`,
  `custom-build`, `cdylib`, ...), `src_path`, `crate_types`. This is how a tool
  finds every binary and the root file of every crate.
- `dependencies[]` per package as declared: name, `req`, `kind` (`dev`,
  `build`, or `null` for normal), `optional`, `target` (platform), `rename`.
- `resolve.nodes[]`: the resolved graph with `deps[].dep_kinds` and enabled
  features. `resolve` is `null` with `--no-deps`.

It gives nothing below the crate level (no modules, items or docs).

Cost: no compile. Local check: 0.05 s (`--no-deps`), 0.11 s (full resolve,
offline). It runs build-free but a full resolve may need the network to fetch
the index or crates if they are not in the local cache; `--offline` and
`--locked` / `--frozen` control this [1]. `--no-deps` lists only workspace
members and does not fetch dependencies [1].

Format: JSON, `--format-version 1` is "the only possible value". Within a
version, compatibility is kept, but new fields and new enum values may appear
[1]. Treat it as stable and versioned.

Maintenance and licence: part of Cargo (MIT OR Apache-2.0). Typed Rust
bindings: the `cargo_metadata` crate, 0.23.1, MIT [37].

Entry points: only target-level ones. It tells you which binaries exist and
their `src_path`. It does not know what is inside them.

## 2. `cargo tree` (Cargo built-in)

Facts: the same dependency graph as `cargo metadata`, printed as a text tree.
Options: `--edges normal,build,dev,features,no-proc-macro`, `--invert`
(reverse dependencies, "who depends on this"), `--workspace`, `--duplicates`,
`--prefix depth|none`, `--format` with `{p} {l} {r} {f} {lib}` [2].

Cost: same as `cargo metadata`. Local check: 0.11 s.

Format: text only. The docs show no JSON output and no stability promise for
the text [2]. Use `cargo metadata` for machine input; `cargo tree` adds no
new facts.

## 3. Reading `Cargo.toml` alone (no Cargo run)

With a TOML parser (`toml_edit`, or the `cargo_toml` crate 1.0.1 [37]) a tool
can read, without compiling and without network:

- `[workspace] members` (globs allowed), `exclude`, `default-members`,
  `[workspace.dependencies]`, `[workspace.metadata]` [3].
- Package name, edition, features, `[dependencies]`, `[dev-dependencies]`,
  `[build-dependencies]`, `[target.'cfg(..)'.dependencies]`, path
  dependencies (these show internal crate edges), and explicit `[lib]` /
  `[[bin]]` tables.
- Framework signals from dependency names: `axum`, `askama`, `worker`,
  `tauri`, `clap`, `rmcp`, `rs-utcp`. This is a reliable, cheap way to tag a
  crate as "HTTP server", "Worker", "desktop app", "CLI" or "MCP server".

Limits: globs must be expanded by hand. Path dependencies in the workspace
directory become members automatically [3], so the tool must add them.
Targets are found by file layout (`src/lib.rs`, `src/main.rs`, `src/bin/*.rs`,
`src/bin/*/main.rs`, `examples/`, `tests/`, `benches/`) unless `autobins` and
similar keys turn this off [4][38]. `cargo metadata --no-deps` does all of
this correctly in about 50 ms, so reading TOML by hand is only worth it when
Cargo is not installed.

## 4. `cargo-modules`

Facts [5]:

- `structure`: the module tree of one crate, with items, visibility
  (`pub`, `pub(crate)`, ...) and `#[cfg(test)]` marks. Text output.
- `dependencies`: a graph of modules, types, traits and functions with
  "owns" and "uses" edges (`--no-uses` removes the use edges). DOT output.
  Filters: `--no-fns`, `--no-traits`, `--no-types`, `--no-externs`,
  `--no-sysroot`. `--acyclic` fails on cycles.
- `orphans`: `.rs` files that no `mod` declaration loads.

It works on one package and one target at a time (`-p`, `--lib`, `--bin`) [5].

How it works: it depends on `ra_ap_*` 0.0.358 crates (`ra_ap_hir`,
`ra_ap_ide`, `ra_ap_load-cargo`, ...) [6]. So it is rust-analyzer inside. It
needs `cargo metadata`, the dependency sources, and (by rust-analyzer
default) build scripts and proc-macros run via `cargo check` [14]. Stable
toolchain. Speed: not measured; expect the same as rust-analyzer loading the
crate (seconds to a minute).

Format: colour text and DOT. No JSON [5]. No stability promise. Not a good
machine interface; better to use the same `ra_ap_*` crates directly.

Maintenance and licence: 0.28.0, released 2026-10-18, MPL-2.0, MSRV 1.98 [6].

Entry points: no.

## 5. `cargo-depgraph`

Facts: the crate dependency graph as Graphviz DOT, built from
`cargo metadata`. Square nodes are workspace members. Edge colours show
kind (normal, dev, build). Dotted edges are optional dependencies [7].
Options include `--all-deps` and `--dedup-transitive-deps` [7].

Cost: same as `cargo metadata`. Format: DOT, no stability promise.

Maintenance and licence: last release 1.6.0 on 2023-12-07, GPL-3.0-or-later
[7][37]. Three years without a release. Adds no facts over `cargo metadata`;
the GPL licence also matters if code is copied.

## 6. rustdoc JSON (`--output-format json`) and `rustdoc-types`

Facts, from the `rustdoc-types` source [11]:

- `Crate`: `root`, `index` (all items by id), `paths`, `external_crates`,
  `format_version`, `includes_private`.
- Each `Item`: `name`, `span` (file and line/column), `visibility`, `docs`
  (the full markdown of `///` and `//!` comments), `links` (resolved
  intra-doc links), `attrs`, `deprecation`, and `inner`.
- `ItemEnum` variants: `Module`, `ExternCrate`, `Use`, `Struct`, `Enum`,
  `Variant`, `Function`, `Trait`, `Impl`, `TypeAlias`, `Constant`, `Static`,
  `Macro`, `ProcMacro`, and more.
- `Module.items` gives the module tree. With `--document-private-items`
  private modules and items are included too.
- `Use` has `source`, `name`, `id` (the resolved target item) and `is_glob`.
  So `use` relations are resolved, not guessed.
- `Impl` has `trait_`, `for_`, `items`, `is_synthetic`, `blanket_impl`. So
  trait implementations are exact, including auto and blanket impls.

Not given: function bodies, so **no call relations** and no route
registrations. `attrs` keeps only some attributes in a typed form; all other
attributes are an `Other(String)` that is "explicitly not covered by the
FORMAT_VERSION" [11]. Whether attribute macros such as `#[tauri::command]`
survive into `attrs` after expansion: not verified. Items made by macros have
no `span` [11].

Toolchain: **nightly-only.** The rustdoc book still lists it under unstable
features, calls the format "experimental", and points to tracking issue
#76578 [8][9]. Local check on stable 1.99.1: "the -Z unstable-options flag
must be passed to enable --output-format=json". With `RUSTC_BOOTSTRAP=1` and
`-Z unstable-options` the stable toolchain wrote `target/doc/<crate>.json`
with `format_version` 61. `cargo-semver-checks` sets `RUSTC_BOOTSTRAP=1` in
the same way [26]. Prebuilt JSON for `std`, `core` and `alloc` comes from the
`rust-docs-json` rustup component (nightly) [8].

Cost: rustdoc runs the compiler front end, so all dependencies must be
downloaded and checked, close to `cargo check` time. Runs once per crate.
Exact time: not measured.

Format: JSON with a `format_version` integer. Version 61 today [11]. The
format changes often and with no compatibility promise [8][25]. Readers must
pin a `rustdoc-types` version per format version. `trustfall-rustdoc-adapter`
handles many versions at once (61.0.6) [27].

Maintenance and licence: `rustdoc-types` 0.61.0 (2026-07-29), MIT OR
Apache-2.0, made from the `rust-lang/rust` source [10][12].

## 7. rust-analyzer (`ra_ap_*` crates, SCIP and LSIF)

### As a library

The `ra_ap_*` crates are rust-analyzer published to crates.io. Version
0.0.370, released 2026-12-07, MIT OR Apache-2.0; new versions come out every
week [17]. The `hir` crate is the main "API Boundary", but the `ide` API is
"explicitly unstable" [13]. Expect breaking changes on every update.

Facts: everything the compiler front end knows, for all crates in the
workspace: module tree, items, visibility, resolved `use` paths, doc
comments, trait impls ("find implementations"), types, references
("find usages"), and macro-expanded code. `ide` has a call hierarchy
(incoming and outgoing calls of a function) [16]. Calls are resolved by
name resolution and type inference, so method calls on concrete types are
exact. Calls through `dyn Trait`, generics and closures point to the trait
method, not the concrete one.

Cost: no full compile. It needs `cargo metadata`, the dependency sources
(network if not cached), and by default it runs `cargo check` to execute
build scripts and to build proc-macros [14]. Flags such as
`--disable-build-scripts` and `--disable-proc-macros` exist on the CLI
commands but make results less exact [14]. Speed: not measured here; usually
seconds to minutes and a lot of memory for large workspaces. It works on the
stable toolchain [13].

### `rust-analyzer scip` and `rust-analyzer lsif`

The CLI has `scip <path>` (writes `index.scip`) and `lsif <path>` [14]. The
CLI says subcommands "do not provide any stability guarantees" [14].

SCIP is a Protobuf format (`scip.proto`) [18]. rust-analyzer's SCIP output
contains, per file, every occurrence of every symbol with a role
(definition or reference), plus symbol information: documentation,
signature, `enclosing_symbol`, and `enclosing_range` for definitions [15].
rust-analyzer writes `relationships: Vec::new()`, so **trait impl
relationships are not in its SCIP output** [15]. The source also reports
known duplicate-symbol bugs for items nested in functions [15].

Call relations from SCIP: a reference to a function symbol that sits inside
another function's `enclosing_range` is a call (or a use). This is
derivable, but it is post-processing, not a ready fact. Not verified locally:
the rust-analyzer component is not installed for the stable toolchain here.

SCIP format versioning: `ProtocolVersion` has only `UnspecifiedProtocolVersion`
[18]. The schema evolves by Protobuf rules (new fields). Licence Apache-2.0,
`scip` crate 0.10.0 (2026-09-03) [18][37].

Entry points: rust-analyzer resolves that a `.route(...)` call is
`axum::Router::route`, so a tool can find route calls exactly. The path and
handler arguments must still be read from the syntax tree.

## 8. `syn`

Facts: a full syntax tree of one file (`syn::parse_file`, features `full` and
`parsing`), with a `visit` trait for walking it [19]. It shows `mod`
declarations, `use` trees, items, attributes and macro calls as tokens.
Doc comments are `#[doc = "..."]` attributes, because the language defines
`///` and `//!` as doc attributes [20].

Not given: name resolution, macro expansion, types. To build the module tree
a tool must follow `mod foo;` to `foo.rs` or `foo/mod.rs` and `#[path]`
itself (`syn-inline-mod` does this [37]). `cfg` gates are not evaluated.
`use` paths are text, not resolved items. Calls are text paths, so call
edges are heuristic.

Cost: no build, no network, no nightly; parsing is fast (milliseconds per
file). Format: Rust types; semver-stable API. Version 3.0.10 (2026-11-09),
MIT OR Apache-2.0 [19][37]. It fails on files with syntax errors.

## 9. tree-sitter with the Rust grammar

Facts: the same kind of syntax tree as `syn`, but error-tolerant and
incremental. tree-sitter-rust parses about 2 to 3 times slower than rustc's
parser on first parse; after an edit the tree updates "in less than a
millisecond" [21]. Queries (S-expression patterns) match code shapes.
`ast-grep` adds code-like patterns with metavariables and YAML rules on top of
tree-sitter [22].

Not given: name resolution, expansion, types. Macro bodies are token trees.

Cost: no build, no network. Licence MIT. `tree-sitter-rust` 0.24.2
(2026-03-27), `tree-sitter` 0.27.2 (2026-11-07), `ast-grep-core` 0.51.3
(2026-11-16) [21][22][37]. Node kind names belong to the grammar and can
change between grammar versions. It works for Rust and Go with one engine,
which matters for archiframe.

## 10. Call-graph tools

- **`cargo-call-stack`**: whole-program call graph and stack use, DOT output.
  Needs nightly, `rust-src`, fat LTO, and an ELF binary. It is "of very
  limited use" for programs that link `std`. Indirect calls are imperfect.
  Last tested nightly 2023-11-13; last release 0.1.16 (2024-10-28), MIT OR
  Apache-2.0 [23][37]. **Not usable** for Axum, Tauri or Worker apps.
- **rust-analyzer call hierarchy** (section 7): the only practical source of
  call edges for these apps [16].
- I found no maintained stand-alone Rust call-graph CLI for std/async code.

## 11. `cargo public-api`

Facts: one line per public item of a library crate, including blanket,
auto-trait and auto-derived impls (`--simplified` hides them). It can diff
the public API against a published version or between git refs [24].

Cost: builds rustdoc JSON, so it needs a **nightly toolchain**
(nightly-2025-11-22 or later for 0.52 to 0.53); it does not need to be the
default toolchain [24]. Diffs against crates.io need network [24].

Format: text lines; no stated stability promise [24]. Library form: the
`public-api` crate. Version 0.53.0 (2026-12-01), MIT [37].

Use for archiframe: "what changed in the public surface of a crate"
between two commits. Libraries only, not binaries.

## 12. `cargo-semver-checks`

Facts: semver breaks between two versions of a library's public API, found by
queries (Trustfall) over rustdoc JSON [25][27].

Cost: generates rustdoc JSON twice (baseline and current). Works on stable,
because it sets `RUSTC_BOOTSTRAP=1` itself [26]. By default it downloads the
baseline from crates.io (network); `--baseline-rev` uses a git revision
instead [25]. Each release supports only some rustdoc format versions [25].

Version 0.52.0 (2026-12-02), Apache-2.0 OR MIT [37].

Use for archiframe: proof that the stable-toolchain path to rustdoc JSON
works in a widely used tool. Its adapter (`trustfall-rustdoc-adapter`) is a
reusable reader across format versions [27].

## 13. Other serious tools

- **guppy** (0.19.1, 2026-09-24, MIT OR Apache-2.0): a graph library over
  `cargo metadata` with reverse-dependency queries, feature-aware queries and
  DOT output. Its companion **determinator** finds which packages changed
  between two revisions [28][37]. This directly answers "what changed" and
  "what does it impact" at the crate level.
- **krates** (0.22.1, MIT OR Apache-2.0): a similar crate graph over
  `cargo metadata` [37].
- **ast-grep** (section 9): pattern rules for entry points [22].
- **rust-code-analysis** (Mozilla): last release 0.0.25 in 2023 [37]. Not
  maintained; skip.

## 14. Entry points: what is exact and what needs pattern matching

No tool above lists entry points. All rows below need syntax pattern matching
(`syn` or tree-sitter). "Exact" means the pattern is fixed by the framework
and literal in the code; "heuristic" means code can build it dynamically.

| Entry point | Syntax pattern | Exactness |
| --- | --- | --- |
| Worker handler | `#[event(fetch)]`, also `scheduled`, `queue`, `start`, `connect` on a fn [30] | Exact. Attribute is literal. |
| Worker binding use | `env.d1("name")`, `env.bucket(..)`, `env.kv(..)` with a string literal [31] | Exact when the name is a literal; joins to wrangler bindings by name. |
| Worker routes | `worker::Router::new().get_async("/:id", ..)` [31], or axum inside `fetch` [30] | Exact for literal paths in one chain. |
| Axum routes | `Router::new().route("/path", get(h))`, plus `nest`, `merge`, `route_service`, `fallback` [32] | Exact for literal paths in a method chain. Heuristic when routers are built in helper fns, loops, or `nest` across functions; the full path needs prefix joining across calls. Paths use `/{id}` syntax in axum 0.8 [32]. |
| clap commands | `#[derive(Parser)]`, `#[derive(Subcommand)]` enums, `#[command(subcommand)]`, `#[command(name = ..)]`; name is the variant name in kebab-case; doc comment is the help text [33] | Exact for derive style (name rule is fixed). Heuristic for builder style (`Command::new(..)`). Running the binary with `--help` is exact but executes code. |
| Tauri commands | `#[tauri::command]` on a fn, registered in `tauri::generate_handler![..]` inside one `.invoke_handler(..)`; only the last call counts [34] | Exact. The macro list is the registered set. |
| MCP tools (rmcp) | `#[tool(name = .., description = ..)]` on methods; name defaults to fn name, description defaults to the doc comment [35] | Exact for literal names. |
| UTCP | `rs-utcp` crate exists (0.3.2) [36][37] | Not verified; no stable macro pattern found. |
| Askama templates | `#[derive(Template)]` + `#[template(path = "x.html")]`; path is relative to `templates/` next to `Cargo.toml` by default [39] | Exact link from struct to template file. |
| Binaries | `[[bin]]` targets and `src_path` from `cargo metadata` [1] | Exact. |

With rust-analyzer a tool can confirm that `route`, `invoke_handler` or
`tool` really resolve to the framework item (not a local name). This turns a
name match into an exact match, at type-check cost.

## 15. `wrangler.toml` / `wrangler.jsonc`

Formats: `wrangler.toml`, `wrangler.json`, `wrangler.jsonc`; Cloudflare
recommends `wrangler.jsonc` for new projects [29]. JSONC needs a parser that
accepts comments and trailing commas.

Facts readable without build or network [29]:

- `name`, `main`, `compatibility_date`, `routes` / `route`, `triggers.crons`.
- `build.command` (Rust Workers use `worker-build`) [29][31].
- `d1_databases[]`: `binding`, `database_name`, `database_id`,
  optional `migrations_dir`.
- `r2_buckets[]`: `binding`, optional `bucket_name`.
- `kv_namespaces[]`: `binding`, `id`.
- `queues.producers[]`: `binding`, `queue`; `queues.consumers[]`: `queue`.
- `durable_objects.bindings[]`: `name`, `class_name`, optional `script_name`.
- `services[]`: `binding`, `service`, optional `entrypoint`.
- `vars`: plain variables (secrets are not in the file).
- `[env.<name>]`: per-environment config. Bindings such as `vars` and
  `kv_namespaces` are **not inherited**, so each environment must be read
  separately [29].

The binding name joins the config to code (`env.d1("binding")`) [31]. The
`migrations_dir` gives the SQL schema files for D1.

## 16. Summary table

Cost: **M** = manifest only (ms, no build); **S** = syntax only (ms to s, no
build); **T** = type-check (rust-analyzer or rustdoc; deps downloaded, build
scripts run; s to min); **N** = needs nightly or `RUSTC_BOOTSTRAP=1`;
**B** = full optimized build.

| Fact | Tool(s) | Cost | Exactness |
| --- | --- | --- | --- |
| Workspace members | cargo metadata [1]; Cargo.toml [3] | M | Exact |
| Crates and targets (lib, bins, tests) | cargo metadata [1] | M | Exact |
| Dependencies between crates (internal and external, kind) | cargo metadata, guppy, cargo tree, cargo-depgraph [1][2][7][28] | M | Exact |
| Reverse deps ("impacts") between crates | guppy, cargo tree `-i` [2][28] | M | Exact |
| Changed crates between commits | guppy determinator [28] | M + git | Exact at crate level |
| Framework tags (axum, tauri, worker, clap, rmcp) | Cargo.toml / cargo metadata [1][3] | M | Exact (dependency present) |
| Module tree | ra_ap / cargo-modules [5][13]; rustdoc JSON [11]; syn + file walk [19] | T; T+N; S | Exact; exact; near-exact (no cfg) |
| `use` relations between modules | ra_ap / cargo-modules [5]; rustdoc JSON `Use.id` [11]; syn [19] | T; T+N; S | Exact; exact; textual |
| Public items | rustdoc JSON, cargo public-api [11][24]; ra_ap [13]; syn [19] | T+N; T; S | Exact; exact; near-exact (no re-export resolution) |
| Doc comments `//!` `///` | rustdoc JSON `docs` [11]; SCIP documentation [15]; syn `#[doc]` [19][20] | T+N; T; S | Exact; exact; exact for written docs |
| Trait implementations | rustdoc JSON `Impl` [11]; ra_ap [13]; syn `impl X for Y` [19] | T+N; T; S | Exact; exact; textual paths |
| Call relations | ra_ap call hierarchy [16]; SCIP + enclosing ranges [15]; syn/tree-sitter | T; T; S | Exact for static calls, partial for dyn/generic; derived; heuristic |
| Call graph of a binary | cargo-call-stack [23] | B+N | Embedded ELF only |
| Public API diff | cargo public-api, cargo-semver-checks [24][25] | T+N, twice | Exact |
| Entry points (routes, commands, tools, handlers) | syn / tree-sitter / ast-grep patterns (section 14) | S | Exact for literal patterns, heuristic otherwise |
| Cloudflare bindings, crons, routes | wrangler.toml / .jsonc [29] | M | Exact |

## 17. Cheap and exact

- Workspace members, crates, targets and binary roots (`cargo metadata --no-deps`) [1].
- Crate dependency graph with kinds, and reverse dependencies (`cargo metadata`, guppy) [1][28].
- Which crates changed between two commits (guppy determinator) [28].
- Framework detection from dependency names (Cargo.toml) [3].
- Cloudflare bindings (D1, R2, KV, queues, Durable Objects, services), crons, routes (wrangler file) [29].
- Doc comments as written (`syn`, `#[doc]` attributes) [19][20].
- Attribute- and macro-based entry points: `#[event(fetch)]`, `#[tauri::command]` + `generate_handler!`, `#[tool]`, clap derive, `#[template(path)]` (syntax match) [30][33][34][35][39].
- Module tree from `mod` declarations by following files (`syn`), apart from `cfg` gates [19].

## 18. Possible but costly

- Resolved module tree, `use` edges, all items, visibility and trait impls: rust-analyzer (`ra_ap_*`, unstable API, weekly releases) or rustdoc JSON (nightly or `RUSTC_BOOTSTRAP=1`, format changes often) [8][11][13].
- Call edges for static calls: rust-analyzer call hierarchy, or SCIP occurrences plus enclosing ranges [15][16].
- Public API lists and public API diffs between commits: `cargo public-api`, `cargo-semver-checks` [24][25].
- Confirming that a matched `route` / `invoke_handler` call is the framework item: rust-analyzer resolution [13].
- Whole-binary call graph: `cargo-call-stack`, embedded targets only [23].

## 19. Cannot be extracted without inference

- What a part "does" in plain words beyond its doc comment (needs a summary, for example by an LLM).
- Concrete call targets through `dyn Trait`, generics, closures, function pointers and callbacks [16][23].
- Routes built dynamically (paths from variables, `format!`, loops, routers passed across many functions) and full nested path prefixes across functions [32].
- clap commands built with the builder API from non-literal values [33].
- Which code path uses which Cloudflare binding when the binding name is not a string literal [31].
- Runtime links between parts: HTTP calls between services, frontend `invoke("name")` calls to Tauri commands (string match only), SQL tables touched by a query string [34].
- UTCP tool definitions (no fixed Rust pattern found; not verified) [36].

## Sources

1. Cargo book, `cargo metadata`: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
2. Cargo book, `cargo tree`: https://doc.rust-lang.org/cargo/commands/cargo-tree.html
3. Cargo book, Workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html
4. Cargo book, Cargo Targets: https://doc.rust-lang.org/cargo/reference/cargo-targets.html
5. cargo-modules README: https://github.com/regexident/cargo-modules
6. cargo-modules 0.28.0 on crates.io (dependencies, licence, MSRV): https://crates.io/crates/cargo-modules
7. cargo-depgraph README: https://lib.rs/crates/cargo-depgraph and https://git.sr.ht/~jplatte/cargo-depgraph
8. rustdoc book, Unstable features (JSON output): https://doc.rust-lang.org/nightly/rustdoc/unstable-features.html
9. Tracking issue for rustdoc JSON: https://github.com/rust-lang/rust/issues/76578
10. rustdoc-types repository: https://github.com/rust-lang/rustdoc-types
11. rustdoc-types source (`FORMAT_VERSION = 61`, `Item`, `Use`, `Impl`, `Attribute`): https://github.com/rust-lang/rustdoc-types/blob/trunk/src/lib.rs
12. rustdoc-types docs: https://docs.rs/rustdoc-types/latest/rustdoc_types/
13. rust-analyzer architecture (API boundaries, stability): https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md
14. rust-analyzer CLI flags (`scip`, `lsif`, `analysis-stats`, stability note): https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/cli/flags.rs
15. rust-analyzer SCIP emitter: https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/cli/scip.rs
16. rust-analyzer call hierarchy: https://github.com/rust-lang/rust-analyzer/blob/master/crates/ide/src/call_hierarchy.rs
17. rust-analyzer releases: https://github.com/rust-lang/rust-analyzer/releases and https://crates.io/crates/ra_ap_ide
18. SCIP repository and schema: https://github.com/scip-code/scip and https://github.com/scip-code/scip/blob/main/scip.proto
19. syn documentation: https://docs.rs/syn/latest/syn/
20. Rust Reference, doc comments: https://doc.rust-lang.org/reference/comments.html
21. tree-sitter-rust: https://github.com/tree-sitter/tree-sitter-rust
22. ast-grep introduction: https://ast-grep.github.io/guide/introduction.html
23. cargo-call-stack README: https://github.com/japaric/cargo-call-stack
24. cargo-public-api README: https://github.com/cargo-public-api/cargo-public-api
25. cargo-semver-checks README: https://github.com/obi1kenobi/cargo-semver-checks
26. cargo-semver-checks rustdoc generation (`RUSTC_BOOTSTRAP=1`): https://github.com/obi1kenobi/cargo-semver-checks/blob/main/src/data_generation/generate.rs
27. trustfall-rustdoc-adapter: https://github.com/obi1kenobi/trustfall-rustdoc-adapter
28. guppy and determinator: https://github.com/guppy-rs/guppy
29. Wrangler configuration: https://developers.cloudflare.com/workers/wrangler/configuration/
30. workers-rs `#[event]` macro: https://docs.rs/worker/latest/worker/attr.event.html
31. workers-rs README (bindings, D1, Router, worker-build): https://github.com/cloudflare/workers-rs
32. axum `Router`: https://docs.rs/axum/latest/axum/struct.Router.html
33. clap derive reference: https://docs.rs/clap/latest/clap/_derive/index.html
34. Tauri, Calling Rust from the frontend: https://v2.tauri.app/develop/calling-rust/
35. rmcp `#[tool]` macro: https://docs.rs/rmcp/latest/rmcp/attr.tool.html
36. rs-utcp: https://github.com/universal-tool-calling-protocol/rs-utcp
37. crates.io API, versions, dates and licences (queried 2026-12-11): https://crates.io/api/v1/crates/{name}
38. Cargo book, Package Layout: https://doc.rust-lang.org/cargo/guide/project-layout.html
39. Askama, Creating templates: https://askama.rs/en/stable/creating_templates.html
