---
type: Spec
title: "ikarita spec 33d — the path of a request in a Rust app: the facts and the work"
description: "The facts of the Rust reader for the picture of 33c: the routes of axum with their joined prefixes, the steps from a handler to each function, template, script and table, the rules to follow a call by its written types, the tables of the migrations, the example, the speed, the order of work and the decisions."
tags: [ikarita, spec, reader, rust, work]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T04:24:49+09:00" }
---

[33c](/spec/33c-request-map-rust.md) says what a person sees. This file has
the facts and the work.

# The data

The reader gives the same facts as the PHP reader gives for the pages to
check (I1), so the card of 33a and the way of one address (I4) need no
second design (D831):

| Fact | What it is |
| --- | --- |
| a **stop** | a place that a request passes: a file, or one function of it |
| a **start** | one route: the part that has it, its label, the place of the route, and the stop of its handler |
| a **step** | a request that passes one stop can also pass the other one; `sure` is false for an approximate step |
| a **table use** (new) | the stop, the name of the table, `read` or `write`, `sure`, and the place of the SQL text |

- The name of a function in a stop is `name`, `Type::name` for a method, and
  `module::name` inside a module that is written in the file. A closure in
  a route is `closure at line N`.
- A template, a script and a style are stops of a whole file.
- `sure` means: **the code can reach it, and the written types say so**
  (D835). It does not mean that each request does it.
- The reader gives only the steps that a request can reach from a start.

The parts, the relations, the stations and the map data do not change with
these facts. The core and the page use them in step 3 (below).

# Which code the reader follows

The reader follows the functions of each crate that has a normal dependency
on `axum`, and of each crate of the repository that such a crate uses by a
path dependency, at each depth. Another repository costs nothing. Test code
is not read.

The parse child reads each file one time, as today. For the followed
crates it also gives the **outline** of the file: the functions with their
parameters, their result and their calls, the fields of the types, the
constants with a text, and the SQL texts. The outline has no syntax tree,
and it has a budget: a file over the budget gives the entry
`Rust files with functions over the limit of the map`.

# The routes

The pattern `axum-route` ([04d](/spec/04d-rust-patterns.md)) stays the source
of the entry points. It now follows the routers between functions (D836):

| Code | What the reader does |
| --- | --- |
| `.route("/a", get(f).post(g))` | one entry point for each method |
| `.route_with_tsr("/a", get(f))` of `axum-extra` | the same as `.route` (D1052) |
| `.route(paths::LIST, get(f))` | the path of a constant, also of a type (`List::PATH`), of `concat!`, of `vpath!` and of `format!` with constants |
| `.merge(orders::router())` | the routes of that function, with no change |
| `.nest("/admin", admin::router())` | the routes of that function, each with the prefix; a function in two nests gives two URLs |
| `let app = app.nest(...)` | the variable is followed in the function |
| `with_state`, `layer`, `route_layer`, a function that takes a router and gives one | the same routes |
| `.fallback(f)` of a router | the entry point `ANY /*`, with the prefix of its nest; the one of a method router (`get(f).fallback(g)`) is no address |
| `.nest_service("/admin", admin::router())` | as `nest`, when the service is a router of the repository |
| `source.routes()` of a trait | the routes of the type that the call gives; a type that the code does not say is each type with the trait (D1018) |
| `let (open, closed) = routers()` | each place of the tuple has its own router |
| two functions with one name and a `cfg` condition | the routes of each one, with the same prefix |
| `on(MethodFilter::GET, f)` | the method of the filter |

- A prefix that the code gives only when it runs is `…` in the label, as in
  31e: `GET /…/orders`. The label is never a wrong path. The entry `Axum
  routes or prefixes that are not a string literal or a string constant`
  names the call.
- **A function with routes that the code only passes as a value** (`serve(ui_routes)`) can get
  a prefix in the other function. When no code calls it, its addresses start with `/…`:
  `GET /…/{*path}` (D1019). The entry `Axum routes of a function that the code passes as a value:
  the map cannot read the start of their address, and shows it as …` names the function.
- **A route in an `if`** shows as each other route. A constant of a type that switches it off
  (`if T::HAS_TEST`) is not read, so the map can show an address that one type does not have.
  The entry `Axum routes behind a condition on a type: the map shows them for each type, also when
  the app does not have them` names the call.
- **A route call that the reader does not know** (`.typed_get(f)`, `Resource::named("users")`, or an
  unknown method of a router with a path and a second argument) gives no address. The entry `Axum routes of a call that the map does not know, for example .typed_get`
  names the call, and the card of each changed part says `The map does not know a route call of this
  app: addresses can be missing.` (D1052)
- A router that no other function uses is a root. A route in a router that
  reaches no root keeps its own path. The reader decides both only after it read
  the routers of all crates (D1014): a function of another crate can use the
  router. Each route belongs to the App with the root.
- The part of the route is the module of its handler, as today (D365), now
  also through a re-export (`pub use`).
- `.route_service`, and `.nest_service` with no router of the repository, are no code of the
  app: the reader does not give them as a route. The static folders come from 28a.

# How a call is followed

The reader finds the function of a call from the text only, with no
compiler:

1. **A path** (`stock::reserve(..)`, `Self::check(..)`): through the
   modules, the `use` items, the re-exports, a glob import, and the library
   of another crate of the repository. When a module and a function have the
   same name (`pub use commit::commit;`), the call takes the function.
2. **A method** (`self.stock.reserve(..)`): by the type of the receiver. The
   types come from the parameters, the fields, the results of functions, the
   struct expressions, and the patterns of `let`, `match`, `if let` and
   `for`, also of a tuple.
3. The wrappers that only hold a value are looked through: `Arc`, `Rc`,
   `Box`, `Option`, `Result`, `Vec`, `State`, `Extension`, `Json`, `Form`,
   `Path`, `Query`, `Cow`, `RwLock`, `Mutex`, a reference, `impl Future`; and
   the methods that give the same value: `clone`, `as_ref`, `unwrap`,
   `await`, `?`, `map_err`, `lock` and so on.
4. **A trait:** a call through `dyn Store`, `impl Store` or `S: Store` goes to
   the one implementation of the repository. With more than one, it goes to
   each one, and the steps are approximate.
5. **An extractor and a reply:** a handler with a parameter of a type that
   has `from_request` or `from_request_parts` in the repository passes this
   function. A handler whose result is a type with `into_response` in the
   repository passes it too. For a `Result`, this is the type of `Ok`: the
   page of an error is not followed.
6. **A macro:** the arguments of `format!`, `join!`, `vec!` and each other
   macro that has Rust expressions are read as code. A macro of the
   repository gives the SQL texts and the calls that it holds.

A method that only its name finds is not followed: a name is no proof (D835).

# The tables

- **The names** come from each `CREATE TABLE` of the `.sql` files and of the
  SQL texts of the code, in the order of the files, with `DROP TABLE` and
  `ALTER TABLE ... RENAME TO`. A file `down.sql` or `*.down.sql` undoes a
  migration, and it is not read. A
  `CREATE TABLE` in a test folder does not count.
- **The use** comes from the SQL texts of a followed function: a string, a
  constant, `concat!`, `format!`, `query!` and the like, `query_file!` and
  `include_str!`. `INSERT INTO`, `REPLACE INTO`, `UPDATE ... SET`, `DELETE
  FROM`, `TRUNCATE` and `MERGE INTO` write. `FROM`, `JOIN` and `USING` read.
- **A name counts only when a `CREATE TABLE` of the repository has it**
  (D837). So a word of a message is never a table. When the repository has
  no `CREATE TABLE`, the names of complete SQL statements count, and they are
  approximate.
- A text whose table name is not fixed gives the entry `SQL with a table
  name that is not a fixed text`, with its place.
- A text that a program logs or gives as an error is not SQL.

# The templates and the scripts

- A function that makes a value of a type with `#[template(path = "...")]`
  shows this template. The folder is `templates/` of the crate, or the
  `dirs` of its `askama.toml`.
- A template passes each template that it names in `extends`, `include`,
  `import` and `from`.
- `<script src>` and `<link href>` with a fixed path pass the file of the
  static folder that the code serves at this path (28a). A query at the end
  (`?v=3`) does not count. An address of another site is no file.
  When the code serves no such path, but one file has the same path, the
  step is approximate.
- An address that a function gives (`src="{{ asset("app.js") }}"`) passes
  the one script or style with this name that the code reads by a fixed path
  (D844). The step is approximate. A call with two texts can be a choice and
  gives no step.
- The reader does not follow a function that a template calls.

# The example

`testdata/examples/rust-request-library` is a small lending library with
invented names, with a folder for each feature. It has each case of this
file: joined routers in two levels, a constant path, a fallback, a closure,
an extractor, a trait with one and with two implementations, a tuple result,
a re-export with the name of its module, a shared function, a macro with
SQL, a constant with SQL that another text starts with, a helper, a table that no `CREATE TABLE` has, a log
text with SQL words, a template with a layout, a part and a script.

`expected/request.txt` has its facts. **A person or an agent writes this file
by hand from the code, before the reader runs.** It has one line for each
route with its handler, its templates, its scripts and its tables, and the
helpers. A test compares it with the reader.

`testdata/examples/rust-request-embedded` is a small app that holds its
scripts and styles in the program (`include_bytes!`), keeps its data in
SQLite and sends e-mails by SMTP.

# The speed

The Rust reader of this version is at most 15 % slower than the one before,
on a large axum app. The two run in turns on the same machine. The count is
the number of instructions of the processor (`/usr/bin/time -l` on a Mac),
because other work on the machine changes the time and not this number.
Another repository is not slower.

The measure of 2026-12-25, for the reader alone, without `cargo metadata`:

| Repository | Instructions |
| --- | --- |
| crates.io | + 6.1 % |
| matrix-authentication-service | + 7.8 % |
| ikarita, with no axum | − 2.3 % |

- The outline has short keys and no empty field in the reply of the parse
  child.
- The reader reads the `.sql` files only when an SQL text of a request asks
  for a table.
- The guard of the parse compares a word with the keywords in one step, and
  a name is copied one time. This helps each Rust repository.

# The picture

The core makes the picture from the facts, for each reader that says that its
steps are what the code can reach. It names no language:

- **The way in** of a start is the file that joins the routers down to the
  route. The reader gives it with the start. The one with the most routes is
  the box of column 1.
- **The routes that are not read** (D1072). A reader gives with `NotFollowed`
  the router libraries of the App whose routes it does not read
  (`RouteGap::Libraries`): for Rust `actix-web`, `aide`, `poem`, `rocket`,
  `utoipa-axum` and `warp`, for Go Fiber, httprouter, Beego, Huma, Connect and
  gRPC-Gateway. A route call that the reader does not know (D1052) is
  `RouteGap::Call`. Only the libraries and the calls of the App itself count: of the crate, of
  the crates that it uses or that use it, or of the packages of the module.
  Another app of the same workspace says nothing about it.
- **The column** of a folder or file directly in `src/` comes only from what
  the requests reach in it (D832).
- **Who asks whom** comes from the steps: from a box to the next box that is
  no helper, also when the way goes through a helper. A box with tables is
  asked only by a step that reaches one of its uses of a table.
- The lines of a picture at rest pass in the free lanes beside the columns.
  So the place of a line needs no search, and the first picture is not
  slower.
- A mark is on each box, and never on the open folder `src/`.
- The compared map comes from a cache with no steps. So a removed file
  is a small box under the helpers.

The keys of the places are in [08a](/spec/08a-places-rows.md), "The picture
of a request and the quiet boxes".

# The order of work

1. **The spec** (this file and 33c).
2. **The facts** in the Rust reader, the example, the tests and the measures.
3. **The core and the page,** after the release with the pages to check:
   the stations, the frames, the helpers, the lines and the words of 33c, the
   card, the committed map, and the entries of `What the map did not look
   for` that the core gives (D782). It starts with the fault of the folder
   `src/` (D839), which is for each Rust crate in the root folder.
4. The other libraries of the table in 33c, one small release for each group.
   Go comes after the first Rust release; its facts are in
   [33e](/spec/33e-request-map-go.md).

# The tests of step 3

- The words `for ...` show completely, for 1, 2, 3 and 12 folders that ask,
  and with names of 30 letters.
- A person points at one box of column 3: exactly the folders that ask it
  light up. The test compares them with the steps.
- No picture has a box for a module of `src/` outside `src/`.
- The person test of 33b, with questions for a Rust app: `Which URLs does a
  change of this file reach?`, `Which code writes this table?`.

# The check with real apps

On 2026-12-25 an independent script took files at random and printed each step
from the route to the file with the line of the code. A reader compared 33
files with the code, with one address for each: 13 of two public apps (atuin,
realworld-axum-sqlx), 10 of crates.io and 10 of a private app. The addresses of
two files were sure and are not proven: a `{% match %}` chooses these
templates, and they are approximate now (D873). The others were right.
crates.io makes most of its routes with utoipa-axum, so its lists are short, and the
card says it.

# The decisions

| Decision | What it says |
| --- | --- |
| D830 | The three columns of an app with no fixed folder names |
| D831 | The same facts as the pages to check, and the use of a table |
| D832 | The rule of the helpers |
| D833 | One line for a frame |
| D834 | The words `for ...` |
| D835 | `can`, and what `sure` means |
| D836 | The routers between functions |
| D837 | The tables come from `CREATE TABLE` |
| D838 | The first libraries |
| D839 | `src/` is there one time |
| D871 | The addresses to check of an app that "can" reach a file |
| D872 | A route passes each file that joins its routers |
| D873 | What is approximate in a template, and the libraries of other routes |
| D1018 | Each router keeps its own prefix: traits, tuples, services and `cfg` |
| D1019 | A router that is passed as a value has an open start |
| D844 | The static folder of the files that the program holds |

# Related

- [33c: what the reader sees](/spec/33c-request-map-rust.md)
- [35b: follow one address](/spec/35b-follow-one-address-rust.md): the facts
  that are new for it
- [33b: the work of the first release](/spec/33b-request-map-work.md)
- [The Rust relations](/spec/04c-rust-relations.md)
