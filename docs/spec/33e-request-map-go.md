---
type: Spec
title: "ikarita spec 33e — the path of a request in a Go app"
description: "The facts of the Go reader for the picture of 33c: the routes of net/http, chi, Gin, Echo and gorilla/mux with their joined prefixes, the steps from a handler to each function, template and table, the rules to follow a call with no type checker, the tables of the migrations and of GORM, the example, the measures, the limits and the decisions."
tags: [ikarita, spec, reader, go, work]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T18:34:46+09:00" }
---

A Go app has a folder for each feature, as a Rust app. So its picture is the
picture of [33c](/spec/33c-request-map-rust.md), and its facts are the facts
of [33d](/spec/33d-request-map-rust-work.md): the stops, the starts, the
steps and the table uses (D860). This file has only the rules of Go.

- The name of a function in a stop is `name`, `Type.Method`, or `closure at
  line N` for a function that is written in a route.
- A step says what the code **can** reach (D835).

# What the first release reads

| Subject | Read | Named in `What the map did not look for` |
| --- | --- | --- |
| Routes | `net/http`, chi, Gin, Echo, gorilla/mux | Fiber, httprouter, Beego, Huma, Connect, gRPC-Gateway |
| Tables | the SQL texts of any library (`database/sql`, sqlx, pgx, the code of sqlc), GORM | ent, Bun, XORM, Squirrel, goqu, goyesql, bbolt, MongoDB |
| Pages | `html/template`, templ | gomponents |

The entry of a library is there only when a Go package imports it. A Go
repository with none of these libraries keeps its map as it is.

**A router type of the App** (D1183). An App can make its own type around a
library: a struct with a router in a field, and methods with the names of the
verbs. The reader does not follow these methods, so it does not know these
routes. It names each file that calls such a method with a fixed path: the entry
is `Go routes on a router type of the app`, and the pages say that addresses can
be missing.

**The helpers of the tests** (D1182). A package that is no test file but only
helps the tests gives no route. It is such a package when it imports `testing`,
is no program, and only such packages and files of tests use it. Without this rule, the server of a test gave its addresses to the App.

# How the reader works

The reader has no type checker (D861). A type checker needs the code of each
library, and then `ikarita map` would need the network or a full build. The
reader uses only the types that the code of the repository writes.

1. The parse child gives an **outline** of each file: its functions, its
   types, its calls and its fixed texts, with no syntax tree. It reads each
   file one time for this and for the older facts.
2. The reader joins the outlines of all packages. It finds the function of a
   call from the types of the parameters, the fields, the results, the
   composite literals and the embedded types.
3. **An interface:** a call goes to the types of the repository that have
   each method of the interface, with the same parameters and results. With
   one such type, the step is sure. With more than one, each step is
   approximate. A type whose package or name says `mock`, `fake` or `stub`
   does not count.
4. **A function in a variable:** each function that the code gives to the
   variable can run. This is also the rule for a function that a function
   gives back (`return h.changePassword`).
5. A method that only its name finds is never a step.

# The routes

One route is one entry point, with its joined path (D862). It replaces the
two patterns of [05c](/spec/05c-go-patterns.md) that joined no router.

| Library | What the reader follows |
| --- | --- |
| `net/http` | `Handle` and `HandleFunc` of the package and of a `ServeMux`; the method in the pattern as it is written; a mux in a mux; `StripPrefix` |
| chi | `Get` to `Trace`, `Method`, `Handle`, `Route`, `Group`, `Mount`, `With`; a function that gives a router |
| Gin | `GET` to `Any`, `Handle`, `Match`, `Group`, a chain of `Use` |
| Echo | `GET` to `Any`, `Add`, `Match`, `Group` |
| gorilla/mux | `HandleFunc`, `Handle`, `Path`, `PathPrefix`, `Subrouter`, `Methods`, `Handler` |

- A router is followed through a parameter, a field, a result and another
  package. A router that two places mount gives its routes two times.
- A path can be a constant, a sum of texts or `fmt.Sprintf`. A part that only
  the running program knows is `…`: `GET /…/bookings`. A path with no fixed
  part at all gives no route, and the entry `... route patterns that the map
  cannot read` has its place.
- When a route has a fixed path and also a path with `…`, only the fixed path
  is on the map. The two come from one mount with a base path that is
  usually empty.
- A list of routes (`for _, r := range routes`) gives one route for each row.
- `Mount` of a value that is no known router gives `ANY /path/*`.

## The code around a handler

- A function that is written around the handler in the route
  (`requireUser(h.list)`), and each middleware that Gin or Echo gets in the
  route, is on the path of the request (D863). The step goes from the handler
  to this function.
- A middleware of a full group (`r.Use(auth)`, `r.With(auth)`) is not on the
  path of each route. It would put the same table on each address. The entry
  `Go middleware that a router runs for a group of routes` says so.

# The tables

1. **SQL texts** have the rules of 33d: a name counts only when a `CREATE
   TABLE` of the repository has it (D837). The part of a migration file after
   `-- +goose Down`, `-- +migrate Down` or `-- migrate:down` does not count.
   This is now also so for Rust.
2. **GORM** (D864): the table of a model is proven by `AutoMigrate`, by a
   method `TableName` or by an embedded `gorm.Model`, or when a `CREATE
   TABLE` has its name. Else the use is approximate. The name follows the rule
   of GORM: `BookNote` gives `book_notes`.
3. `Find`, `First`, `Count` and the like read. `Create`, `Save`, `Updates`,
   `Delete` and the like write. The model is the argument, or the value of
   `Model` or `Table` in the chain. `Preload` and `Joins` also read the table
   of their field.
4. A name that is not fixed gives the entry `SQL with a table name that is
   not a fixed text`.

# The pages

- A page belongs to the function that names it (D865). A shared function that
  only shows a page with the name of its caller is a helper.
- The name of a template is a `define` or the name of a file, as
  `html/template` finds it. A template passes each template that it uses, and
  each script and style of a served folder, as in 33d.
- A function in `x_templ.go` is the page `x.templ`, when this file is beside
  it.

# The picture

The picture is the one of 33c: three columns, the same words, the same lines.
Only the frame is different, because a Go module has no folder `src/`: its
code is in `internal/`, in `cmd/`, in folders at the top or in the folder of
`go.mod` itself (D867).

1. **One frame holds the code of the module.** Its name is the kind of the
   parts: `Go packages`. It is no folder, so its name has no `/`. The frame
   gives the number of the code files.
2. **Each folder of code is a box.** A folder at the top with no code file
   directly in it gives its own folders: `internal/api/`, `cmd/server/`. A box
   has this complete name; the words `for api/` have the last folder only,
   when one box has this name.
3. **A file beside `go.mod` is a box when a request passes it,** or when it
   joins the routers. The other ones are together in one small box, `other
   files`, with their number (D868). It is also the box of the root package.
4. A small box of a file counts the boxes that use it. The files of one
   package use each other with no import, so this number comes from the steps.
5. **The pages** are the deepest folder that holds each page and no box:
   `web/templates/`. A page beside code (templ) stays in the box of its
   package.
6. A folder at the top keeps its quiet box when most of its files are in no
   box of the frame: `static/` with one package and many pictures (D868).
   Its reason says what is in it: `styles`, `settings`, `HTML of the app`. Only
   when nothing says it, the reason is the module (D870): the box says `part of the Go module`, and
   the card and the title have its name. A box with two reasons and no room for
   both says the first one (D874).
7. The code of another App below the folder (a second `go.mod`, a web app in
   `ui/`) is not in the frame.
8. When only the way in asks for data, the line `asks` starts at the way in.
9. The small boxes have the rule of 33c: at most 12 rows, the ones with the most
   users first, then `+N more` (D848). `other files` has no such number, so it
   can be under `+N more`.
10. A folder that holds code or pages of the picture is never the box of the
    static files. Its served folder in it is the box: `web/static/`.

The rule names no language. An App whose own file is not a code file (a
manifest) and whose reader follows a request gets this frame.

# The served folder

The rules of [28a](/spec/28a-content-and-static-folders.md) read one file. When
the path of a served folder has a name that this file does not give, the
reader takes the text from the outlines (D869):

- a constant of another file or of another package gives its text;
- a setting before a fixed folder, as in `filepath.Join(cfg.StaticParent,
  "static")`, is not known, and its usual value is the folder where the
  program starts. So `static` counts, but only when the repository has this
  folder at one of the starts of 28a. Else the entry `static folders that the
  code names by a path that is not a fixed text` stays.

# The example

`testdata/examples/go-request-workshop` is a small workshop that lends tools,
with invented names. It has four programs: chi with sqlc and templates, Gin
with GORM, `net/http` with interfaces, and gorilla/mux with Echo. Its
`expected/request.txt` is written by hand from the code before the reader ran
(33d, "The example").

`testdata/examples/go-root-package` is an app with all its code beside
`go.mod`: the other files, the served folder with a setting before it, and the
reasons of the folders.

# The addresses to check

The card and the committed map say which addresses can use a file, as for Rust
(33c, D835, D875).

1. A route has the files that its steps reach. It has also the file with the
   route, and each file that makes one of its routers or puts one in another
   one: a change there can change the address.
2. An address is in the closed row of the approximate ones (D956) when the code does not prove the step: an
   interface whose types have different methods, or a function that the code
   takes from a list or a map of its package. A type that only embeds another
   one has the same method, so it adds no doubt.
3. Short sentences say what the list can miss: `This list can miss an address.
   The map does not follow a call through the middleware of a router, an
   interface of a library, a field or a list. It also does not follow a function
   that a library or a template calls, or a job or a goroutine that starts
   outside the request.` The middleware is there only when a router has some.
   When the module also uses a library of the third column of the first table
   for routes, one more sentence names it.
4. In the committed map, the page of a package has one line for each file
   directly in its folder ([09c](/spec/09c-committed-map-pages.md)).

**The comparison**, on 2026-12-25: each address of each `.go` file of three
public apps, with the call graph of a type checker
(`golang.org/x/tools`, VTA). The list of the files is complete, not a sample.

| App | Files of Go with addresses | Addresses in them | Approximate | Wrong with no `approximate` |
| --- | --- | --- | --- | --- |
| miniflux | 291 | 3767 | 16 | 0 |
| wakapi | 144 | 1474 | 9 | 0 |
| gotify | 39 | 340 | 0 | 0 |

- The call graph confirms 5146 of the 5581 addresses. 57 more are in the file
  with the route itself. The other 378 are in the five files that make the
  routers, which rule 1 adds; these files were read by hand.
- The 227 addresses of templates and browser files were compared by name: each
  file has its name in another file of the same route.
- The comparison found addresses that were missing. Two causes are corrected: a
  call in `append(all, more(x)...)`, and a function in a map of the package.
  The rest is what the sentence names: in gotify, the functions that run after
  a user is deleted, and the sign-in check of a group of routes. One case is
  open: in wakapi a generic function gives the handler of `/leaderboard`, so
  the list of `main.go` does not have this address.

# The measures

The reader was compared with a type checker (`go/types` with a call graph) on
six public apps, on 2026-12-25:

| Fact | The same |
| --- | --- |
| the routes that both have | 638 |
| the handler of these routes | 629 (98.6 %) |
| the uses of a table, without the one app with goyesql | 1909 of 1925 (99.2 %) |
| uses that only this reader gives | 37; 33 of them are the code around a handler, which the comparison did not follow |

**The speed:** the reader needs fewer instructions than before, because the
older patterns read the tree of a file again. The rule is at most 15 % more
(33d).

| Repository | Instructions |
| --- | --- |
| miniflux | − 9.7 % |
| wakapi | − 12.7 % |
| writefreely | − 8.4 % |
| listmonk | − 8.5 % |
| gotify | − 11.6 % |
| golang.org/x/text, with one route | − 28 % |
| kong, with no route | − 11.8 % |


# The limits

- A library in the third column of the first table is only named.
- A query that a program loads by its name from a file (goyesql) gives no
  table.
- A handler that a library makes (a file server, a captcha) is a route with no
  handler in the map.
- A route that only a value of the running program chooses is not found.
- The picture is there only for a module with a route that the reader reads.
  Each other module keeps its folder map.
- The columns 2 and 3 keep each box. An app with many packages that answer has
  a high picture, and the page makes it smaller.
- **A database that only a build tag adds is not on the map.** The reader
  reads the files that `go` builds with no tag (05a). An app that imports its
  SQLite driver only in a file with `//go:build sqlite` shows its other
  database only. An app that imports three drivers in built files shows three.
  **Open, for a later step:** such a database must be on the map, with the tag
  in its words. The lead accepted it; it is not built.
- An embedded folder with a Go package in it is no static folder (D715): it
  keeps its quiet box.
- A content folder at the top (`content/`) is a quiet box with no line, as in
  33c. Its card names the package that reads it, but the view Impact puts no
  mark on the box of this package.

# The decisions

| Decision | What it says |
| --- | --- |
| D860 | The same facts and the same picture as Rust |
| D861 | No type checker |
| D862 | One route with its joined path, for five libraries |
| D863 | The code around a handler |
| D864 | The proof of a table of GORM |
| D865 | A page belongs to the function that names it |
| D866 | A line with no end in a folder goes around its frame ([08b](/spec/08b-places-lines.md)) |
| D867 | One frame for the code of a module, with a box for each folder of code |
| D868 | The files that no request passes are one box, and a folder that is mostly not drawn keeps its quiet box |
| D869 | The path of a served folder from the outlines, also after a setting |
| D870 | A folder below a root package says what is in it |
| D874 | The reason of a quiet box is never cut |
| D875 | The addresses to check |
| D1180 | An open package shows its files ([33i](/spec/33i-inside-a-folder.md)) |
| D1181 | The database of a package |
| D1182 | A package that only helps the tests gives no route |
| D1183 | The files with routes that the reader does not read |

# Related

- [33c: what the reader sees](/spec/33c-request-map-rust.md)
- [33d: the facts and the work](/spec/33d-request-map-rust-work.md)
- [The Go reader](/spec/05a-go-reader.md)
- [The Go patterns](/spec/05c-go-patterns.md)
