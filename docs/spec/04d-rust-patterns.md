---
type: Spec
title: "ikarita v0 spec — the Rust reader: entry-point patterns"
description: "The six entry-point patterns of the Rust reader of ikarita v0 (Axum, Worker, rmcp, clap, Tauri, Askama) and the entries of what the Rust reader did not look for."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:18:08+09:00" }
---

This file is the fourth of four files on the Rust reader. It specifies the
entry-point patterns of Rust in v0, one section each, and the entries that
the Rust reader gives for "what the map did not look for". The crates and
the words "normal dependency" and "test item" are in
[the first file](/spec/04a-rust-reader.md). The boundary of a pattern is
in [the patterns](/spec/03c-patterns.md).

# Entry points and pages

Each pattern is a separate small unit in the reader, with its own example
(D79, D106). These rules apply to all patterns:

- A pattern gets the parsed files of one crate: the root files and the
  module files of the targets that count. It keeps no state between
  crates. Each item that it gives has a label and a place.
- A pattern takes a small summary of each file while the reader holds
  its syntax tree for the walk, and then finds its items from the
  summaries of the files in the order of the unit (04b, "The memory of
  the reader"). The result is the same as if the pattern read the trees
  of the files, in the same order.
- A pattern runs only on a crate that has a normal dependency on its
  library (the column "Needs" below). Reason: the match is on the text,
  and the dependency removes most false matches.
- A pattern does not look inside test items.
- The reader adds the pattern identifier, and finds the **owner** of an
  entry point or a page: the deepest part that contains the code at its
  place. That is a module (also a module written inside a file), the
  binary part for the code in the root file of a binary (D366), or the
  crate for the code in a root file. One exception: a route of
  `worker-router` whose handler is a path that resolves to a module of
  the same crate belongs to that module (D365, "worker::Router routes").
- The `pattern` of an entry point is the identifier in the table.
- The interface types are machine values (D111): `rest`, `mcp`, `cli`,
  `worker` (the handlers `fetch`, `scheduled`, `queue`) and `desktop` (a
  Tauri command). The examples below show the word of the view in front
  of the label, for example `REST GET /products`.

| Pattern | Needs | Gives | Interface type | Example label |
| --- | --- | --- | --- | --- |
| `axum-route` | `axum` | entry points | `rest` | `GET /products` |
| `worker-event` | `worker` | entry points | `worker` | `fetch` |
| `worker-router` | `worker` | entry points | `rest` | `GET /api/items/:id` |
| `rmcp-tool` | `rmcp` | entry points | `mcp` | `tool find_product` |
| `clap-command` | `clap` | entry points | `cli` | `shop export` |
| `tauri-command` | `tauri` | entry points | `desktop` | `command load_orders` |
| `askama-template` | `askama` | pages | none | `orders/list.html` |

## Axum routes

The reader follows the routers between functions, for the picture of
[33c](/spec/33c-request-map-rust.md). The rules, with a table of the calls,
are in [33d](/spec/33d-request-map-rust-work.md) (D836).

**Matches:** each method call `.route(<path>, <method router>)` with two
arguments, in any expression and in any function, each
`.route_with_tsr(…)` of `axum-extra`, which is the same route and also
sends the URL with another `/` at its end to it (D1052), and each `.fallback(f)`.

- `<path>` is a string literal, a constant with a text, or `concat!` or
  `format!` of them.
- `<method router>` is a chain, also one that a function of the repository
  gives, or `on(MethodFilter::GET, f)`. The chain is: a call `f(...)` whose function path ends
  with a method name, then zero or more method calls. Each call in the
  chain whose name is a method name gives one entry point. A call with a
  different name in the chain (for example `.layer(...)`) is skipped.
- The method names and their words: `get` GET, `post` POST, `put` PUT,
  `delete` DELETE, `patch` PATCH, `head` HEAD, `options` OPTIONS, `trace`
  TRACE, `connect` CONNECT, `any` ANY.

**Prefixes of `.nest`:** the prefix of a route is the first argument of
each `.nest(<prefix>, <router>)` around it, from the outside in, also when
the router comes from a variable or from another function. Remove one `/`
at the end of each prefix, join the prefixes, and add the path. A path `/`
under a prefix gives only the prefix, or `/` when the joined prefix is
empty. A prefix that is not a fixed text is `/…` in the label, and the
reader adds the entry `Axum routes or prefixes that are not a string
literal or a string constant`, with the place of the call.

**Label:** `<METHOD> <full path>`, with the path exactly as written (also
`{id}` or `:id`). A fallback is `ANY /*`, with its prefixes. **Place:** the
line of the path; for a fallback, the line of the call.

**Owner:** the module of the handler, also through a re-export.

**Does not match:**

- a path that is not a fixed text: the same entry, with the place of the
  call;
- a method router that the reader cannot follow (a parameter,
  `get_service(...)`): the entry `Axum routes with a method router that
  the map cannot read`, with the place of the call;
- `.route_service` and `.nest_service`: the entry `Axum routes from
  .route_service and .nest_service` says so;
- the other route calls of `axum-extra` (`.typed_get(f)` and the other
  `.typed_…`, `.route_service_with_tsr`, `Resource::named("users")`), and each unknown
  method of a router with a path and a second argument: the entry `Axum routes of a
  call that the map does not know, for example .typed_get`, with the place of
  the call (D1052).

```rust
// the example rust-pattern-axum-route: crates/api/src/routes/mod.rs
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/products", get(products::list).post(products::create))
        .nest("/orders", Router::new().route("/{id}", get(orders::show)))
        .nest("/admin", admin::router())
}
```

Gives `REST GET /products`, `REST POST /products` and `REST GET
/orders/{id}`. The routes inside `admin::router()` have the prefix
`/admin`.

## Worker handlers

**Matches:** a function with the attribute `#[event(...)]` or
`#[worker::event(...)]` whose arguments contain `fetch`, `scheduled` or
`queue`.

**Label:** that word: `fetch`, `scheduled` or `queue`. **Interface type:**
`worker`. **Place:** the line of the attribute.

**Does not match:** `#[event(start)]`, `#[event(email)]`,
`#[event(connect)]`. The routes of `worker::Router` are the pattern
`worker-router` (below; D364 changes D129).

```rust
#[event(fetch)]
async fn fetch(req: HttpRequest, env: Env, _ctx: Context) -> Result<Response<Body>> { ... }
#[event(scheduled)]
async fn nightly(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) { ... }
```

Gives, owned by the part that contains them: `Worker fetch`,
`Worker scheduled`.

## worker::Router routes

The pattern `worker-router` (D364). It needs `worker` and gives entry
points of the interface `rest`.

**Matches:** a chain of method calls whose first receiver is a call whose
path ends with `Router::new` (no argument) or `Router::with_data` (one
argument). Each method call of the chain with **two arguments** and a name
of the table gives one route. Each other call (`.run(req, env)`, `.await`)
is skipped. The chain is walked one time, so a long chain costs its
length. An axum chain (`.route(...)`) never matches.

| Method names | Word |
| --- | --- |
| `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `connect`, `trace`, each also with `_async` | the name in capitals, without `_async` |
| `on`, `on_async`, `or_else_any_method`, `or_else_any_method_async` | `ANY` |

**Label:** `<WORD> <path>`, the path exactly as written (`/items/:id`,
`/files/*path`). **Interface type:** `rest`. **Place:** the line of the
path literal.

**The owner: the module of the handler** (D365). The second argument is
the handler. When it is a path that resolves by the rules of 04c (in the
module of the call, with its alias table) to a module part of the same
crate, that module owns the route. Else the owner by place stays: a
closure, a function of the same module, a function in another crate (its
`path` fact already gives a line), the name of a re-export. The owner is
approximate, as a `path` fact: a re-export moves it. The reader settles
the owner in the relations step, where the lookup of all modules exists.
So the line from a website ([22c](/spec/22c-website-api-pages.md), D310)
reaches the module that answers the route.

**Does not match:** a path that is not a string literal gives the entry
`worker::Router routes that are not a string literal`, with the line of
the method name. A router that a variable or a function holds between two
statements, a router passed to a function, or a route in a macro: the
fixed entry `worker::Router routes that are not in one chain from
Router::new` says so.

```rust
Router::new()
    .get_async("/api/items", items::list)
    .post_async("/api/items", create)      // use items::create;
    .delete("/api/items/:id", |_, _| Response::empty())
    .run(req, env)
    .await
```

Gives `REST GET /api/items` and `REST POST /api/items` on
`module:items-worker::items`, and `REST DELETE /api/items/:id` on the part
of the call.

## rmcp tools

**Matches:** a function, free or in an `impl` block, with the attribute
`#[tool]`, `#[tool(...)]`, `#[rmcp::tool]` or `#[rmcp::tool(...)]`. The
attribute on an `impl` block is not a tool.

**Label:** `tool <name>`. The name is the string literal of
`name = "..."` in the attribute, or else the name of the function without
`r#`. **Interface type:** `mcp`. **Place:** the line of the attribute.

**Does not match:** a name that is not a string literal (the reader then
uses the name of the function); prompts and resources.

```rust
#[tool_router]
impl ShopTools {
    #[tool(description = "Find a product by its name")]
    async fn find_product(&self, ...) -> ... { ... }
    #[tool(name = "place_order")]
    async fn order(&self, ...) -> ... { ... }
}
```

Gives `MCP tool find_product` and `MCP tool place_order`.

## clap derive commands

**Matches:** the derive style of clap. The reader uses the attributes
`#[command(...)]` and the older `#[clap(...)]` in the same way.

1. A **root** is a struct or an enum with `Parser` in its derive list (the
   last name of the path). A root enum takes its variants as its
   subcommands, and is never an entry point itself.
2. The **name of a root** is the string literal of `name = "..."` in its
   `#[command]` attribute, or else the name of the crate (clap uses the
   package name).
3. The **subcommands** of a struct are given by its field with
   `#[command(subcommand)]`: the last name of the type of the field, after
   `Option<…>` and `Box<…>` are removed, names an enum with `Subcommand` in
   its derive list. The reader looks for that enum by its name in the same
   file first, then in the other files of the crate in the order of the
   stable names of their parts. If there is no such enum, add the entry
   `clap subcommands that the map does not find`, with the place of the
   field; the command gives no entry point, unless its field is an
   `Option<…>` (step 7).
4. Each variant of a subcommand enum is a command, except a variant with
   `#[command(skip)]` or `#[command(external_subcommand)]`. A variant with
   `#[command(flatten)]` puts the commands of its enum at this level; each
   flattened enum is on the path (step 8) before the commands of the level
   are walked. A flattened enum that the map does not find gives the same
   entry, at the field.
5. The **name of a variant** is the literal of `name = "..."` in its
   `#[command]` attribute. Else it is the name of the variant in the case of
   `rename_all = "..."` of the enum, or kebab-case when there is none. The
   case is exactly the result of the `heck` crate, as clap uses it:
   `ExportCsv` gives `export-csv`.
6. A variant has subcommands when it has `#[command(subcommand)]` (a tuple
   variant with one enum), or when its one field is a struct with a field
   `#[command(subcommand)]`, or when it is a struct variant with such a
   field.
7. An entry point is each command with no subcommands, and each command
   whose subcommand field is an `Option<…>`. A root with no subcommands is
   one entry point.
8. An enum that is already on the path from the root is not walked
   again; step 7 decides if its command is an entry point.

**Label:** the names from the root to the command, with one space between
them. **Interface type:** `cli`. **Place:** the line of the variant, or of
the struct for a root. The place of a field is the line of its name (of
the first name of its type for a field with no name). **Owner:** the
deepest part that contains that place.

**Does not match:** the builder style (`Command::new(...)`): the entry
`clap commands made with the builder API` says so. A `name` that is not a
string literal is not read: the reader uses the name of the crate or of
the variant.

```rust
// the example rust-pattern-clap-command: package jobs-cli, src/main.rs
#[derive(Parser)]
struct Cli { #[command(subcommand)] command: Commands }
#[derive(Subcommand)]
enum Commands { #[command(subcommand)] Orders(OrdersCommand), Sync }
#[derive(Subcommand)]
enum OrdersCommand { Export, ListOpen }
```

Gives `CLI jobs-cli orders export`, `CLI jobs-cli orders list-open`,
`CLI jobs-cli sync`, owned by `crate:jobs-cli`.

## Tauri commands

**Matches:** a function with the attribute `#[tauri::command]` or
`#[tauri::command(...)]`; or with `#[command]` / `#[command(...)]` when the
same file has a `use` item that imports `tauri::command` with no other
name (`use tauri::command as cmd;` does not count).

**Label:** `command <name of the function without r#>`. **Interface
type:** `desktop`. **Place:** the line of the attribute.

**Does not match:** the reader does not check the list in
`tauri::generate_handler![...]`, because it is a macro call. A command
that the app does not register is still listed. The entry `whether a
Tauri command is registered` says so.

```rust
#[tauri::command]
async fn load_orders(state: State<'_, AppState>) -> Result<Vec<Order>, String> { ... }
```

Gives `Desktop command load_orders`.

## Askama templates as pages

**Matches:** a struct or an enum with `Template` in its derive list and an
attribute `#[template(...)]` with `path = "<literal>"`. This gives a
`Page`, not an entry point (D33).

**Label:** the path literal as written, for example `orders/list.html`.
**Place:** the line of the `#[template` attribute.

**Does not match:** a template with `source = "..."` and no `path`.

```rust
#[derive(Template)]
#[template(path = "orders/list.html")]
struct OrderList { orders: Vec<Order> }
```

Gives the page `orders/list.html`.

## UTCP

v0 has no pattern for UTCP (D106). The entry `UTCP entry points` is a
general entry of
[the content of a part](/spec/02b-part-content.md), so the Rust reader
does not give it.

# What the Rust reader did not look for

The reader gives these entries of `notLookedFor` (D46). The shape, the
order and the general entries are in
[the content of a part](/spec/02b-part-content.md). A "crate exists" entry
is given only when the reader found at least one crate. An entry "for each
case" is given one time for each place.

| When | `text` | `place` |
| --- | --- | --- |
| a crate exists | `calls through a trait` (D45, D859) | null |
| a crate exists | `Rust relations through a re-export, a glob import or a method call` | null |
| a crate exists | `which Rust code a cfg condition or a feature turns off` | null |
| a crate exists | `Rust code inside macro calls` | null |
| a crate exists | `static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir` | null |
| a crate uses `axum` | `Axum routes from .route_service and .nest_service` | null |
| a crate uses `axum` | `checks that a layer does before an Axum handler` | null |
| a crate has a route call that the reader does not know | `Axum routes of a call that the map does not know, for example .typed_get` | the first call |
| a crate uses `utoipa-axum` or `axum-extra` | `Axum routes of utoipa-axum, and of TypedPath in axum-extra` | null |
| a crate uses `actix-web`, `rocket`, `warp` or `poem` | `Rust routes of actix-web, Rocket, Warp and Poem` | null |
| a crate uses `diesel` or `sea-orm` | `tables of Diesel and SeaORM` | null |
| a crate uses `minijinja`, `tera`, `maud`, `handlebars`, `leptos` or `rinja` | `Rust templates of a library other than askama` | null |
| a crate uses `worker` | `worker::Router routes that are not in one chain from Router::new` | null |
| a crate uses `clap` | `clap commands made with the builder API` | null |
| a crate uses `tauri` | `whether a Tauri command is registered` | null |
| each file | the four entries of the folders of [28a](/spec/28a-content-and-static-folders.md) | the first call |
| each case | `Rust modules with no file` | the `mod` item |
| each case | `Rust files that more than one mod item declares` | the second `mod` item |
| each case | `Rust modules more than 64 deep` | the `mod` item of level 65 |
| each case | `Cargo packages under a workspace that does not include them` | the `Cargo.toml` |
| each case | `Cargo.toml files that cannot be read` | the `Cargo.toml`, with the line when it is known |
| each case | `Cargo.toml files that are templates` | the `Cargo.toml` |
| each case | `Cargo workspace members that are not in the repository` | the line of `members` |
| each case | `Cargo dependencies whose folder is not in the repository` | the line of the `path` |
| each case | `Cargo packages whose workspace is not in the repository` | the `Cargo.toml` |
| each case | `copies of published crates` | the `Cargo.toml` of the copy |
| each case | `Cargo targets whose root file is not in the tree` | the `Cargo.toml` |
| each case | `binding names that are not a string literal or a string constant` | the call |
| each case | `Axum routes or prefixes that are not a string literal or a string constant` | the call |
| each case | `SQL with a table name that is not a fixed text` | the text |
| each case | `Rust files with functions over the limit of the map` | the file |
| each case | `worker::Router routes that are not a string literal` | the call |
| each case | `Axum routes with a method router that the map cannot read` | the call |
| each case | `clap subcommands that the map does not find` | the field |
| each case | `Rust files with paths over the limit of the map` | the file |

- "A crate uses X" means that a crate has a normal dependency on X.
- The place of a `mod` item, a call or a field is its file and the line of
  its first token after the attributes: the word `mod`, the name of the
  method of the call (`route`, `nest`, `d1`), or the name of the field.
  The place of a `Cargo.toml` and of a file has a null line. The budget of
  paths is in [the relations](/spec/04c-rust-relations.md).
- For each Rust file that `syn` cannot parse, except a test file, the
  reader also gives the entry `files with a syntax error` of
  [the content of a part](/spec/02b-part-content.md), with the place of
  the file and a null line (see
  [the modules](/spec/04b-rust-modules.md)). For each file that a limit
  refuses (its size, its tokens, its depth, or a parse child that
  stopped on it), except a test file, it
  gives instead the entry `files too large or too deeply nested to read`, with the place of the file and a null
  line.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D33 | Entry points and pages (pages are lists, not boxes) |
| D46 | What the Rust reader did not look for |
| D79 | Entry points and pages |
| D106 | Entry points and pages; UTCP |
| D111 | Entry points and pages (the interface types `worker` and `desktop`) |
| D129 | Worker handlers (D364 changes it) |
| D364, D365 | worker::Router routes |
| D366 | Entry points and pages (the owner in the root file of a binary) |
| D163 | What the Rust reader did not look for (the budget of paths; a file whose parse child stopped) |

# Related

- [The content of a part](/spec/02b-part-content.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The patterns](/spec/03c-patterns.md)
- [The Rust reader: files, manifests, crates](/spec/04a-rust-reader.md)
- [The Rust reader: modules](/spec/04b-rust-modules.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The core](/spec/07a-core-map.md)
