---
type: Spec
title: "ikarita v0 spec — the parts"
description: "Specifies the tree of parts, the roles, the kinds, the labels, the outputs, the tags, the link to the code, the span of a module written inside a file, the facts of a data store, and the rules of sameness."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T02:31:57+09:00" }
---

This file is the first of five files on the model of ikarita v0. It
specifies the tree of parts, the roles, the kinds, the labels, the outputs, the tags,
the link to the code, the span of a module written inside a file, and the
facts of a data store. It also gives the rules of sameness that apply to
the whole map data. [The stable names](/spec/02d-stable-names.md)
specifies the stable name of each part.

[The content of a part](/spec/02b-part-content.md) specifies the entry
points, the descriptions, the relation "uses", what the map did not look
for, and the files of a part. [The map data](/spec/02c-map-data.md)
specifies the JSON format. This file does not specify how a reader finds
each fact (see the reader files) or how the core joins the facts (see
[The core](/spec/07a-core-map.md)).

The map data holds only facts of the code (D69). The core adds the other
values (the name of the repository, the commit, the compared map, the age of
a description, the places of the boxes) around the map data, for the
interactive page and for a snapshot. They are never in the map data.

# The tree of parts

The map is a tree of parts (D31). Each part has at most one parent. A part
with no parent is on level 1.

| Role | Parent | Can contain |
| --- | --- | --- |
| app | none (level 1) | parts inside an app |
| inside | an app, or a part inside an app | parts inside an app |
| data, outside, job | none (level 1) | nothing |

- Level 1 holds all apps, all data, all outside services and all jobs
  (D31, D204): today all crates, all Go modules and all data stores. A crate
  in a folder inside the folder of a different crate is still on level 1. A
  Go module in a folder inside a different Go module is still on level 1.
- The modules of a crate form a tree, as deep as the code goes (D31).
- The Go packages of a Go module are one flat list (D31). The parent of each
  Go package is its Go module, also when its folder is inside the folder of
  a different package.
- A level is the set of parts with the same parent. Level 1 is the set of
  parts with no parent.

# Roles

Each part has one role (D204). The five roles are the same in each
language, and the list is closed.

| Machine value | Role | What it is |
| --- | --- | --- |
| `app` | App | A unit that runs or is built: it has its own manifest or entry. A library is an app too. |
| `inside` | Inside an app | A unit of code inside an app: a module, a package, a folder or a file of code. |
| `data` | Data | A place that keeps data. |
| `outside` | Outside service | A service of another owner that the code calls (D207). |
| `job` | Job | Code that runs on a time or on a message, which the configuration declares (D206). |

- A **code part** is a part with the role `app` or `inside`. Each other part
  has facts in place of a description, and it has no output, no tag and no
  file.
- A **data store** is a part with the role `data`.
- The core, the committed pages and the interactive page use only the role,
  the form and the word of a part. They have no rule for one kind (D204,
  D214). The one exception is the grammar of the stable names of v0
  ([The stable names](/spec/02d-stable-names.md)).
- From `0.1.0-alpha.7`, the catalog join of the core gives the outside
  services and the databases outside Cloudflare
  ([21a](/spec/21a-services-databases.md)), and the Wrangler and
  JavaScript readers give the jobs ([21c](/spec/21c-jobs.md)). Their kinds
  (`service`, `database`, `cron-trigger`, `queue-consumer`, `vercel-cron`)
  and their facts are in those files.

# Kinds

Each part has one kind (D32, D33). A kind is a machine value with lowercase
letters, digits and `-`, and a letter first. The list of kinds is open: each reader declares its
kinds, each with its role, its form and its word
([The reader boundary](/spec/03a-reader-boundary.md)). The word is in the
map data too, and it is on the box and on the card (D32).

| `kind` | `role` | `form` | `word` | Reader |
| --- | --- | --- | --- | --- |
| `crate` | `app` | `plain` | crate | Rust |
| `module` | `inside` | `plain` | module | Rust |
| `binary` | `inside` | `plain` | binary | Rust: the root file of a `bin` target of a crate with a library (D366) |
| `go-module` | `app` | `cut` | Go module | Go |
| `go-package` | `inside` | `cut` | Go package | Go |
| `d1` | `data` | `plain` | D1 database | Wrangler |
| `r2` | `data` | `plain` | R2 bucket | Wrangler |
| `kv` | `data` | `plain` | KV namespace | Wrangler |
| `queue` | `data` | `plain` | queue | Wrangler |
| `durable-object` | `data` | `plain` | Durable Object | Wrangler |
| `content-folder` | `data` | `plain` | content folder | the core, from the paths that the code reads ([28a](/spec/28a-content-and-static-folders.md)) |
| `route-file`, `template-folder`, `config-folder` | `inside` | `plain` | routes, templates, settings | the reader of the framework: the way in, the pages and the settings of an App ([33a](/spec/33a-request-map.md)). They have facts in place of a description |
| `static-folder` | `inside` | `plain` | static folder | the reader of its website ([28a](/spec/28a-content-and-static-folders.md)) |

- **The form.** `form` is `plain` or `cut`. `cut` is the second form of the
  shape of an app and of a part inside an app, with cut corners. It keeps
  two languages of one repository apart. Each other role has only `plain`
  (D215).
- **The word.** A reader can give one part a more exact word than the word of its
  kind, for example the framework of a website. The word is a fixed text of
  the reader, not a text of the repository.

## What is not a part

These things are never parts (D35):

| Thing | What it becomes |
| --- | --- |
| A third-party crate or Go module | A tag on the part that uses it, when the reader lists it as important; else nothing |
| A test: a test target, a file in `tests/`, a module only for tests (a `cfg` that needs `test`, for example `#[cfg(test)]`), a Go file `*_test.go`, a package with only test files, a folder `testdata/` | Nothing |
| An example, a benchmark, a build script (`build.rs`) | Nothing |
| An environment of a Wrangler configuration | A fact of each data store that it declares |
| An entry point or a page | An item in a list of the part that owns it (D33) |
| An external service, a database outside Cloudflare | Nothing in v0 (D33); the map says so. From `0.1.0-alpha.7`, a part when a package of the catalog names it ([21a](/spec/21a-services-databases.md), D273) |

A module written inside a file (`mod x { … }`) is a part, the same as a
module in its own file (D118). A module that is only for tests is not a
part, and the modules inside it are not parts (D35, D118).

# Stable names

Each part has a stable name made from its kind and its path in the code
(D34). [The stable names](/spec/02d-stable-names.md) specifies them: the
grammar, the crate key, the modules of a crate with several targets, and
the error when two parts get the same stable name.

# Labels

The label is the name on the box.

| Kind | Label | Example |
| --- | --- | --- |
| crate | the package name | `shop-api` |
| module | the last segment of the module path | `orders` |
| Go module | the folder; for the root folder, the module path in `go.mod` | `tools/sync`, `example.com/fleet` |
| Go package | the short path inside the Go module; `.` for its root package (D131) | `internal/supplier`, `.` |
| data store | the resource name, or the binding name when the data store has no resource name (D116; see [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)) | `shop-production`, `CACHE` |

# Outputs

The output of a part says what it produces (D36).

| Machine value | Word | Meaning |
| --- | --- | --- |
| `library` | library | Other code can use it. |
| `binary` | binary | It is a program that a person or a machine runs. |
| `worker` | Worker | It runs as a Cloudflare Worker. |
| `desktop-app` | desktop app | It is a desktop app. |
| `website` | website | It gives pages that a browser shows (D227). |

- Only a code part has outputs. A crate has one or more outputs. A Go package has exactly one: `binary`
  for a package `main`, else `library`. A module, a Go module and a data
  store have no output (an empty list).
- A part has each output at most once. The list is in the order of the
  table above.
- The map data and the facts of a reader hold the machine value. The word
  is only in the views.
- The reader decides each output. The rules for a crate are in
  [The Rust reader](/spec/04a-rust-reader.md): `worker` replaces
  `library`, and `desktop-app` replaces both `library` and `binary`.

# Tags

A tag names an important third-party library that a part uses (D35). A tag
is the name of the library exactly as the manifest writes it: for the Rust
reader, the Cargo package name, for example `axum` or `tauri`.
[The Go reader: descriptions, relations and tags](/spec/05b-go-content.md)
defines the tag of a Go library, for example `chi`. A tag is not changed
to lowercase.

- Each reader has its own fixed list of important libraries, and the tag of
  each. The lists are in the reader files. A library that is not in the list
  gives no tag.
- Only a code part has tags. In v0 a tag is on a crate (from its normal Cargo dependencies) or on a Go
  package (from its imports). Other parts have no tags.
- The tags of a part are unique and sorted in byte order.

# The link to the code

```text
Place { path, line | null }
```

- `path` is the path of a file from the root of the repository, with `/`
  between the names, and no `./` at the start (D28). It never names a
  folder.
- `line` is the line number, from 1. It is null when the place is the whole
  file.

| Kind | `code` |
| --- | --- |
| crate | the root file of its main target, line null |
| module in its own file | the file of its first `mod` item, line null |
| module written inside a file | that file, the line of the word `mod` |
| Go module | its `go.mod`, line null |
| Go package | the first file that gives its package doc comment; when none, its first built file in byte order (see [The Go reader](/spec/05a-go-reader.md)); line null |
| data store | the first Wrangler file in byte order that has an entry of it, and the lowest line of an entry of it in that file |

## The span of a module written inside a file

```text
Span { path, firstLine, lastLine }
```

Each part has a field `span`, after `code`. It is null for each part,
except a module written inside a file (`mod x { … }`). For such a module,
`span` holds the lines of its `mod` item: from the first line of its
attributes and doc comments to the line of its closing brace. `path` is
the file, as in `code`. The lines inside include the lines of the modules
written inside it. The core uses `span` to see that such a module changed
(see [The core: the change](/spec/07c-core-change.md)), because it has no
file of its own (D118).

# Facts of a data store

```text
Fact { name, value }
```

Only a part that is not code has facts. A code part has an empty list, with
one exception: the Ruby reader gives a code file the fact `base-class` and a
Rails app the fact `module` (D424, D426), and a static folder has the facts
of its files ([28a](/spec/28a-content-and-static-folders.md), D503). A route file has the fact `urls`, the number of the URLs that its own files
declare (D1071), and a folder of
templates or of settings has the facts of its files
([33a](/spec/33a-request-map.md)). The facts of a data store
describe it (D52). They have these names, in this order. Each value is a string.
[The Wrangler reader: data stores](/spec/06b-wrangler-stores.md) says when
each fact is present and how each value is read.

| `name` | Word | Value |
| --- | --- | --- |
| `binding` | binding | a binding name |
| `database-name`, `bucket-name`, `queue-name`, `class-name` | database name, bucket name, queue name, class name | the resource name; none for a KV namespace |
| `defined-in` | defined in | the Wrangler file of the Worker that holds the class of a Durable Object |
| `script-name` | script name | the `script_name` of a Durable Object whose Worker is outside the repository |
| `environment` | environment | `<environment>`, or `<environment>: <resource name>` when the resource name there is not the label |
| `producer` | producer | the Worker that sends to a queue |
| `consumer` | consumer | the Worker that takes the messages of a queue |
| `worker` | Worker | the name of a Worker whose Wrangler file declares the data store |
| `wrangler-file` | Wrangler file | the path of a Wrangler file that declares the data store |
| `files`, `folders`, `shown-at`, `served-at` | files, folders, shown at (approximate), served at | the facts of a content folder and of a static folder ([28a](/spec/28a-content-and-static-folders.md)). A part with `files` has facts in place of a description (D503). They are the last names of the list. |

Order: by name in the order of the table, then by value in byte order. Two
equal facts are one fact.

# Sameness

The same code gives the same map data, byte for byte, on each computer
(D69, D72). The map data must not contain:

- a date, a time, a duration or a commit;
- an absolute path, the name of the clone folder or of a temporary folder,
  a user name or a host name;
- the name of the repository or of its remote;
- the version of ikarita, of `go` or of a system;
- the value of an environment variable;
- a value that depends on the order of the file system, on a hash order or
  on a random number;
- a number with a fraction.

A path in the map data always uses `/` between the names, and never `.`
or `..` names. A `\` is a byte of a name (Linux and macOS allow it in a
file name), never a separator: a folder `back\slash` is mapped as each
other folder. The pages encode it as each other byte (09a, 09c).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28 | The link to the code |
| D31 | The tree of parts; Stable names; Labels |
| D32 | Kinds |
| D204, D206, D207, D214, D215 | Roles; Kinds |
| D33 | Kinds; What is not a part |
| D34 | Stable names (the rules are in the stable names file) |
| D35 | What is not a part; Tags |
| D36 | Outputs |
| D52 | Facts of a data store |
| D69, D72 | Sameness; the introduction |
| D116 | Labels (the resource name) |
| D118 | What is not a part; The span of a module written inside a file |
| D131 | Labels |

# Related

- [The content of a part](/spec/02b-part-content.md)
- [The map data](/spec/02c-map-data.md)
- [The stable names](/spec/02d-stable-names.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, manifests, crates and tags](/spec/04a-rust-reader.md)
- [The Rust reader: modules](/spec/04b-rust-modules.md)
- [The Go reader](/spec/05a-go-reader.md)
- [The Go reader: descriptions, relations and tags](/spec/05b-go-content.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The core](/spec/07a-core-map.md)
