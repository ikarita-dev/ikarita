---
type: Spec
title: "ikarita spec 33c — the path of a request in a Rust app: what the reader sees"
description: "The picture of 33a for a web app in Rust with no fixed folder names: src/ open one time with three columns (the way in and the helpers, the folders that answer, the folders that are asked for data), the templates, the static folder and the store; the rule of the helpers, the words on the lines and on the cards, what \"can\" means, and what the map says when it did not look."
tags: [ikarita, spec, page, layout, rust]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T15:06:17+09:00" }
---

This file says what a person sees. [33d](/spec/33d-request-map-rust-work.md)
has the facts, the example, the speed and the order of work. The two rules
and the stations are in [33a](/spec/33a-request-map.md).

# The problem

A framework of PHP or Ruby gives the folders their names: the controllers,
the models, the views. A Rust app has no such names. One app has a folder
for each feature, with its routes, its SQL and its helpers together. Another
app has some files directly in `src/`. So the map cannot know a station from
the name of a folder, and today it draws no path of a request:

- `src/` is a small quiet box, and its modules stand outside it. This is a
  fault for each Rust crate in the root folder of a repository, also for one
  with no route: rule 1 of 33a says that `src/` is there one time and holds
  its modules (D839).
- The templates are a quiet box, but most requests end in one.
- Most lines go to helpers that each file uses. They hide the path.
- No line has a word.

# The form

```text
 ┌ src/ ───────────────────────────────────────────────┐
 │ the way in       the folders         the folders    │      ┌ templates/ ─┐
 │                  that answer         that are asked │ ───▶ │ orders/     │
 │ ┌ routes.rs ┐    ┌ orders/ ──┐       ┌ stock/ ────┐ │shows │ layout.html │
─┼▶│ 41 URLs   │ ─▶ │ 18 URLs   │ ────▶ │ 3 tables   │ │      └──────┬──────┘
 │ └───────────┘runs│ 4 tables  │ asks  │ for orders/│ │       loads │ scripts
 │  helpers         └───────────┘       └────────────┘ │      ┌──────▼──────┐
 │  clock.rs  9     ┌ billing/ ─┐                      │      │ static/     │
 │  text.rs   6     └───────────┘                      │      └─────────────┘
 └──────────────────────────┬──────────────────────────┘
          reads and writes  ▼
                         PostgreSQL
```

- **`src/` is open one time,** and holds each of its folders and files. A
  workspace with one crate that answers opens the folder of this crate
  first, when each other part of level 1 is a library: `crates/web/src/` is
  one frame, as a chain of folders in the tree. With one more program (a
  worker, a command, a module of another language) level 1 comes first,
  because it shows them all.
- **A Go module has no `src/`.** Its frame is `Go packages`, by the rule of
  [33e](/spec/33e-request-map-go.md) (D867). The rest of this file is the
  same for it.
- **A crate in the root folder** is the repository itself, so its picture
  comes first also with other programs: each one is in the quiet box of its
  top folder.
- **Column 1, the way in:** the file or the folder that joins the routers,
  with the number of the URLs that it joins and of the files that give them
  (D1071). When the reader knows that it does not read the routes of a library
  of this App, or does not know a route call of it, the box says it beside the number, and the line at the bottom
  says it too: `5 URLs · more are not read` (D1072). Under it are the
  **helpers** (below), as small boxes.
- **Column 2, the folders that answer:** each folder or file directly in
  `src/` that holds the code of a URL. The one with the most URLs is first.
  A folder that calls an outside service is last, so that its line down to
  the service does not cross the others. The box says the number of URLs,
  the most frequent starts of the URLs, its own main tables, and
  `N inside ›`.
- **Column 3, the folders that are asked for data:** each folder or file
  with no URL whose code a request reaches, and that reads or writes a
  table. The box says the number of tables, **for whom** it does this, and
  its main tables.
- **At the right:** the templates, as rows of folders (at most 12, then
  `+N more`), and the static folder under them. This is the folder at the
  top with the most scripts and styles that the pages load, for example
  `assets/`, also when the code serves only a folder in it. An App that
  serves more folders has a box for each one (D844).
- **Below:** the stores and the outside services, in one row when the row is
  at most a quarter wider than the App (D848). The database says how many
  tables a request can reach (D845), and of how many: `36 of 37 tables` (D1145). The server of an SMTP library has the
  words `host in the settings` (D846).
- Each other top folder is a quiet box with its reason (D759). When the
  repository has other Apps, the box of their top folder says so:
  `1 Go module, 2 jobs`.

A URL is one address: `GET /orders` and `POST /orders` are one URL. The card
has one row for each method.

A mark on a box of `src/` is only its sign, as on a small box: the words `for
...` and the button keep their room.

When a column is too high for the window, the last line of the longest boxes
goes first, then the boxes with the least to say become small ones. No box
of the columns 2 and 3 goes away. A column is as wide as its longest line of facts, so no line is cut.

An App with one source file (`main.rs` or `lib.rs`) has the same picture: its
file is the only box of `src/`. This box is the App itself, so it has the card
and the mark of the App.

A folder that answers and is also asked is one box, in column 2. The two
rules of 33a win: no box leaves its folder, and no name is made.

## The main tables of a folder

A box names at most three tables: the ones that this folder asks more than
each other folder does. When two folders ask a table the same number of
times, both can name it. The card has them all.

## An app with no route

The picture keeps the places of 08a. A folder at the top that holds the
parts of the picture is a frame around them, with its name (D839):

- This is `src/` of a crate, `crates/` of a workspace with one crate, and
  the same folder of an app in another language.
- The parts beside the folder keep their own rows: the ones that use its
  parts are above it, the others are below it.
- A removed part of the folder stays in the frame, in the view Change.
- Two such folders in one picture stay quiet boxes, as today.
- On level 1, a crate in the root folder beside other crates is the box of
  its `src/`, as in the list: there is no second box `src/`.
- In the list, the row `src/` of a crate is the crate. So the frame is the
  box of the crate, and a click on it opens the card of the crate.

# The helpers

**A part is a helper when no request reaches a URL, a table, a page or an
outside service in it** (D832). The rule has no list of names and no
threshold: a file with the name `utils.rs` that asks the database is no
helper, and a file that each folder uses but that asks nothing is one.

- A helper is a small box with the number of the parts that use it.
- It has no line at rest. A person who selects it sees each part that uses
  it. This is the answer to question 4 for this file.
- The helper with the most users is first. With the same number,
  the alphabet decides. There are at most 12 rows, and the last one is
  `+N more` (D848). A click on it shows the others in the picture.
- The view Change never hides a changed helper, or a helper at an end of a new
  or removed line (D1016): the list can then be longer.
  The view Impact shows them all when the selected part or a part with a
  direct relation to it is under `+N more`.
- **The open folder in the view Impact** (D1172). The boxes in the folder have
  the marks. The folder has a mark only when no box in it has a direct one: a
  database that only the manifest names is used by the folder. The folder and
  its box `other files` can be one part of the map, but they are two steps of
  a way: what the folder uses is not what these files use. A way can go
  through the folder, for example `web/ → Go packages → PostgreSQL`, and its
  words then have the name of the folder.
- **Two columns of helpers** (D1173). A long list makes the picture high, so
  each box gets small, also when the window has much free width. The helpers
  then stand side by side: the most used one is at the left, the next one at
  its right, and so on by row. `other files` is last, and `+N more` is below.
  - The two columns come only when the complete picture is smaller than its
    full size in a window of 1440 × 900, and gets at least one tenth larger.
    A new place for a small gain is not worth it.
  - The boxes of now decide it, for the three views. So a helper keeps its
    place when a person goes from Structure to Change, unless a new or removed
    one is before it.
  - No name is cut: each column has the width of its own texts. The boxes
    above have the width of both.
  - A line to or from a box at the left goes between two rows, and never
    through the box at its right.
  - It is for the open folder of a Rust, a Go or a Python app. The picture
    inside a folder ([33i](/spec/33i-inside-a-folder.md)) and the ones of PHP,
    Ruby and TypeScript have another layout and do not change.
- A part that no request reaches is not a helper of a request (a command, a
  job, code that only a test uses). It is a small box too, with its reason:
  `program`, `library`, `command` or `no request`.

# The lines

**When several items of a frame have the same relation to the same target,
the frame has the one line** (D833). So a picture at rest has:

| Line | From | To | Word |
| --- | --- | --- | --- |
| the request | the browser | the way in | `request` |
| one shared line | the way in | each box of column 2 | `runs` |
| one shared line | column 2 | each box of column 3 | `asks` |
| one line | the frame `src/` | the templates | `shows` |
| one line | the templates | the static folder | `loads scripts` |
| one line for each store | the frame `src/` | the store | `reads and writes`, `reads` or `writes` |
| one line for each service | the box that calls it | the service | the word of the service |

A box whose code only names a type or an error of a library calls no service, so
it has no such line (D1178).

The word of a service comes from its kind: `takes payments`, `signs in`,
`sends messages`, `sends e-mails`, `keeps files`, `asks` (AI). Each other
kind and each web address has `calls` (D847).

## The shared line must not say too much

The shared line `asks` joins each box of column 2 with each box of column 3.
Alone, it says that each folder asks each other folder. That is not true. So:

- **Each box of column 3 names the folders that ask it:** `for orders/` or
  `for orders/, billing/`. It names at most two. With three or more it
  says the number: `for 5 folders`. It never says `for orders/ +1` (D834).
- **These words are never cut.** When the box has too little room, the names
  of the tables go first, then the names become a number. A test fails when
  the end of these words does not show.
- **When a person points at a box or selects it, only its real pairs light
  up:** the folders that it asks, and the folders that ask it. The other
  boxes of the shared line stay quiet. The real pairs are also what the view
  Change marks as new or removed.
- The words `for ...` come from the steps of the requests (33d), not from a
  `use` line. **On a box with tables, only a step that reaches the use of a
  table in this folder counts.** A page that only needs a type of `stock/`
  does not ask it for data.

# The words of the card

**The map says what the code can reach, not what each request does**
(D835). A function that a request calls can have a branch that this request
never takes. The map reads the text of the code and does not run it. So the
card always says `can`:

| The fact | The words |
| --- | --- |
| a table that a request reaches | `can read orders`, `can write orders`, `can read or write orders` |
| a page | `can show orders/list.html` |
| a file that a change impacts | `Addresses to check`, as in 33a, with the line `Each of these routes can use this file.` |

- The way of one address is in [35b](/spec/35b-follow-one-address-rust.md).
- The card explains it one time: `"Can" means: the code of the route can
  reach it. A request does not always do it.`
- **A step that the code does not decide is approximate**, and its address is
  in the closed row at the end (D956): a call through a trait with more than one
  implementation in the repository. The map gives each one, and never
  chooses. A template that a `{% match %}` of another template chooses is
  approximate too (D873).
- **A name alone is never a step.** The map follows a call only when the
  written types or paths say which function it is. A call that it cannot
  follow gives no step. The entry of the list "What the map did not look
  for" says it.
- The check of the sign-in is on the card and not in the picture, because
  almost each URL has it. A check that a handler takes as a parameter (an
  extractor) is a step. A check in a layer is not read, and the map says so.

# The addresses to check

The section of [33a](/spec/33a-request-map.md) is on the card in the views
Impact and Change, and on the pages of the committed map (D871). For a Rust
app:

- **A route uses each file that joins its routers** (D872): a change of a
  `.nest` in one of them changes the address.
- **The code of a library crate** has the routes of the apps that reach it.
- **The folder of the templates** has no part. Its card has the section too,
  and each of its rows says how many routes can show it. In the view Change,
  a changed row has the sign `~`, also a row that `+N more` hides at rest.
- **A file with SQL** that the code holds (`include_str!`, `query_file!`) has
  its addresses on the page of the App.
- The column with the page of a route is not there: a route can show more
  than one template.
- On a box of `src/`, the number of routes to check takes the place of the
  number of URLs. So the button `N inside ›` and the words `for ...` stay.

**What the list can miss** is at its end, in two short sentences: `This list
can miss an address. The map does not follow a layer, a job, a function that a
template calls or a trait of a library.` When the app uses a library whose routes
the map does not read (utoipa-axum, aide, actix-web, Rocket, Warp, Poem), a third
one says: `The map does not read the routes of utoipa-axum: many
addresses can be missing.`

# What the map covers

| | Covered first | Next | Then |
| --- | --- | --- | --- |
| Routes | axum | actix-web | Rocket, Warp, Poem |
| Database | SQL text of sqlx, rusqlite, tokio-postgres and each other library that takes SQL as text | Diesel, SeaORM | |
| Templates | askama | minijinja, Tera | maud and other templates in Rust code |

An app that uses a library of the first column and one of a later column
gets the picture with the facts that the map has. **The map says what it did
not look for,** by the name of the library, only when the app uses it:

- `Rust routes of actix-web, Rocket, Warp and Poem`
- `tables of Diesel and SeaORM`
- `Rust templates of a library other than askama`
- `Axum routes of utoipa-axum, and of TypedPath in axum-extra`
- `Axum routes from .route_service and .nest_service`
- `Axum routes of a call that the map does not know, for example .typed_get`, with its place (D1052)
- `checks that a layer does before an Axum handler`

An app with no route that the map can read has no station. It keeps the
places of 08a, with `src/` open one time.

A command that `main.rs` finds by a comparison of texts is not read. It is a
limit that the general entry `entry points of frameworks with no pattern`
already says.

# Decisions covered

D830 to D839, D844 to D849 and D871 to D873, in [decisions](/decisions.md).

# Related

- [33a: what the reader sees](/spec/33a-request-map.md)
- [33d: the facts and the work](/spec/33d-request-map-rust-work.md)
- [The Rust patterns](/spec/04d-rust-patterns.md)
