---
type: Spec
title: "ikarita v0 spec — the reader boundary"
description: "Specifies what a reader is, what it receives and gives back, its errors, the rules that each reader obeys, the outside commands, and the patterns."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T18:34:46+09:00" }
---

This file specifies the boundary between the readers and the core: what a
reader receives, what it gives back, how it reports an error, and which
outside commands it can run. It does not specify how each reader finds
its facts (see the reader files), how the core joins the facts (see
[The core](/spec/07a-core-map.md)), or the shapes of the facts (see [The parts](/spec/02a-parts.md),
[The content of a part](/spec/02b-part-content.md) and
[The stable names](/spec/02d-stable-names.md), together "the model").
[Example repositories](/spec/03b-example-repositories.md) specifies how a
reader is added and tested.

# Readers and the core

A reader is the code that reads one type of thing in a repository and gives
facts to the core (D74). v0 has three readers (D74):

| Identifier | Reads | Kinds of its parts |
| --- | --- | --- |
| `rust` | Rust crates: `Cargo.toml` and Rust files | `crate`, `module` |
| `go` | Go modules: `go.mod` and Go files | `go-module`, `go-package` |
| `wrangler` | Wrangler files: `wrangler.toml`, `wrangler.json`, `wrangler.jsonc` | `d1`, `r2`, `kv`, `queue`, `durable-object` |

- In v0 a reader is Rust code inside the one binary of the tool (D75). The
  list of readers is fixed when the tool is built. The tool loads no
  plugin, and it runs no program of the repository and no outside program
  as a reader (D75).
- A reader gives facts only. It never draws, writes a file, reads git, or
  decides how the map looks (D76).
- The core is the part of the tool that is not a reader. It makes the list
  of files, runs the readers, checks and joins their facts into one map,
  makes the map data, draws the views, writes the files and runs the check
  (D76).
- The order of the table above is the **reader order**. The core runs the
  readers at the same time (see [The core](/spec/07a-core-map.md)). The
  result does not depend on the order in which they finish, because the
  core sorts all facts.
- A pattern is a small unit inside a reader that finds the entry points or
  the pages of one framework (D79, D106). [The patterns](/spec/03c-patterns.md)
  specifies its boundary and the patterns of v0.

# The files that a reader sees

The core gives each reader the root folder of one tree and the list of the
files of that tree. A reader must read no file that is not in the list, and
must give no fact that comes from such a file, also when an outside command
reports it.

The core makes the list. The reader does not read git (D76). The tool obeys
`.gitignore` (D18):

| Tree | The list |
| --- | --- |
| The working folder | The files that git tracks, plus the files that git does not track and does not ignore (`git ls-files -z --cached --others --exclude-standard`). A tracked file that is deleted in the working folder is not in the list. A path with an empty name, `.` or `..` is left out, in the list of an index too: git never writes one, but an index that somebody else made can have it, and it can name a file outside of the repository (D1093). |
| An exported tree (the index for the hook, an older commit for the change view) | The files of that tree, as the core exported them. |
| An example repository in a test | Each file in the folder of the example. |

In each case:

- The list holds regular files only. A symbolic link, a submodule and a
  folder are not in the list.
- Each path is relative to the root folder, with `/` between the names,
  with no `./` at the start. The list is sorted in byte order, with no
  duplicate.
- The root folder is an absolute path. A reader uses it only to read files
  and to run commands. It never puts it in a fact.
- The list never contains the files of `docs/ikarita/`: the core takes them
  out. The pages have the folders of the parts, for example
  `…/resources/views/`, so the committed map could else change the facts.

## A link and a large file

A repository can come from a stranger, so each read of it has a guard (D1080):

- **No symbolic link.** The tree has only regular files, and no file below a
  folder that is a link now, as git does. The files that ikarita itself uses
  (`ikarita.toml`, a description file, the setup, `AGENTS.md`) are not read through
  a link, at the path or on the way to it, and a FIFO or a device is not opened.
- **A limit of size.** A manifest, a template or a schema has at most 10 000 000
  bytes. A larger one is not read: a manifest gives `manifest-unread` with the
  reason `it is larger than 10000000 bytes (10 MB)`, and each other one the entry
  `files too large or too deeply nested to read`. A description file and
  `ikarita.toml` have at most 16 000 000 bytes. The code files have the limits of
  their reader.
- The core makes the hash of a file over 10 000 000 bytes in pieces, from its bytes
  as they are, so also a change of only a comment counts there.

## Skipped folders

This is the one list of skipped folders for all readers: `testdata` (test
data; the example repositories of ikarita are in such a folder),
`node_modules` (packages of other projects), `target` (the build output of
Cargo), `vendor` (copies of third-party code), and each name that starts
with `.` (for example `.git`, `.wrangler`). A **skipped path** is a path
that has a folder with one of these names.

The list applies to the **candidates of manifests** only: a `Cargo.toml`,
a `go.mod` or a Wrangler file in a skipped path is not a candidate, and
`recognises` does not see it. The list does not apply to the files of a
module: a module folder of the Rust reader with such a name (for example
`src/target/` for the module `target`) is read normally, and its files
belong to that module. No part owns each other file in a skipped path (see
[The content of a part](/spec/02b-part-content.md)).

A reader can skip more folders, and its file says which and where: the Rust
reader skips `tests`, `examples` and `benches` for its candidates and as
the folders directly in a crate folder
([The Rust reader](/spec/04a-rust-reader.md)); the Wrangler reader skips
`tests`, `examples` and `benches` for its candidates; the Go reader skips
the folders that `go list ./...` skips, also a name that starts with `_`.

# The boundary

The listing shows the types and the functions. It is not an
implementation. The shapes of `Place`, `Span`, `Text`, `Fact`,
`EntryPoint`, `Page` and `NotLookedFor` are in the model. Each field of
`PartFact` that `Part` also has has the meaning of the model.

```text
Reader
  id() -> ReaderId                       // "rust" | "go" | "wrangler"
  kinds() -> [PartKind]                  // each kind of its parts (02a)
  recognises(files: [Path]) -> bool      // true when the list has a file that it reads
  read(tree: Tree, run: CommandRunner) -> Facts | ReaderError
  parseServer() -> ParseServer | null    // its side in the parse child (03e); null: it parses no file

Tree           { root: AbsoluteFolder, files: [Path] }
PartKind       { value: string, role: Role, form: Form, word: string }
Facts          { parts: [PartFact], uses: [UsesFact],
                 notOwned: [Path], left: [(Path, reason)],            // left: why the reader leaves a file out, for the list "Parts" (12d, D751)
                 notLookedFor: [NotLookedFor],
                 served: [ServedFact],
                 packages: [PackageFact], variables: [VariableFact],  // 0.1.0-alpha.7 (21a)
                 runs: [RunsFact],                                    // 0.1.0-alpha.7 (21c)
                 mains: [WorkerMainFact],                             // 0.1.0-alpha.11 (07e, D361)
                 addresses: [AddressFact], routes: [RouteFact],
                 varAddresses: [VarAddressFact],                      // 0.1.0-alpha.8 (22a)
                 pathCalls: [PathCallFact],                           // 0.1.0-alpha.8 (22c)
                 joins: [StableName], hosts: [StableName],            // 0.1.0-alpha.13 (27a, D423); also of the PHP reader (31a, D556) and the Python reader (32a)
                 folderWords: [FolderWord],                           // 0.1.0-alpha.13 (27b, D431)
                 inside: [StableName],                                // 0.1.0-alpha.13 (27a, D440)
                 localCalls: [LocalCallFact], listens: [ListenFact], // 0.1.0-alpha.13 (27c, D441)
                 unreadRoutes: [Path], testHelpers: [StableName],     // 0.1.0-alpha.65 (33e, D1182, D1183): files with a route that is not read, parts that only help the tests
                 reads: [ReadFact] }                                  // the paths that the code reads (28a, D541)
FolderWord     { folder: Path, word: string }  // the word of a known folder of an App of hosts (27b)
LocalCallFact  { from: StableName, port: u16, address: string, variable: string?, place: Place }  // a local address (27c)
ReadFact       { from: StableName, path: Path, open: bool, place: Place }  // path: from the root, in the tree or not; open: the code adds names to it (28a)
ListenFact     { app: StableName, port: u16 }  // a program that listens on a port (27c)
ServedFact     { fromPath: Path, toPath: Path, place: Place, name: string,
                 servedAt: string? }  // served-folder (19d); also of the Go and the Rust reader (28a, D715); servedAt: where the code serves the folder, when a fixed text says it
WorkerMainFact { file: Path, main: Path, place: Place }  // the main of one scope of a Wrangler file, from the root (07e)
PartFact       { name, kind, role, form, word, label, parent: StableName | null, outputs: [string],
                 docComment: Text | null, manifestDescription: Text | null,
                 facts: [Fact], tags: [string], entryPoints: [EntryPoint], pages: [Page],
                 code: Place, span: Span | null, ownFiles: [Path], folder: Path | null,
                 folderIsDeclared: bool,
                 sharedNames: [PartSharedName],
                 leftOut: [(reason, int)] }          // for an app (19b)
UsesFact       { from: StableName, to: StableName | null, toName: SharedName | null,
                 fact: FactKind, place: Place }      // exactly one of to and toName
SharedName     { type: "binding", kind: string, name: string }          // in toName
PartSharedName { type: "binding", kind: string, name: string, place: Place }  // on a part
Role           = "app" | "inside" | "data" | "outside" | "job"
Form           = "plain" | "cut"
FactKind       = "cargo-dependency" | "go-import" | "package-dependency" | "import"
               | "binding" | "served-folder" | "served-folder-above" | "use-line" | "path"

CommandRunner
  run(command: "go", args: [string], folder: Path) -> Output | RunError
  parseChannel(reader: ReaderId) -> ParseChannel | null   // null: the reader serves its requests itself
ParseChannel
  ask(request: bytes, limit: Duration) -> bytes | ParseStop
ParseStop      = Stopped                          // the files of the request are refused (D163)
               | Failed           { message: string }   // the reader stops with Internal
ParseServer
  stack() -> int                         // the stack of the thread that serves
  serve(request: bytes) -> { reply: bytes, work: int }  // work: the tokens parsed
Output         { stdout: bytes, stderr: bytes, success: bool }  // stderr without the root
RunError       = MissingCommand   { command: "go" }
               | CommandFailed    { command: string, folder: Path, message: string }
               | Internal         { message: string }

ReaderError    = ReadFailed       { path: Path, message: string }
               | CommandFailed    { command: string, folder: Path, message: string }
               | SameStableName   { name: StableName, places: [Place] }
               | Internal         { message: string }
```

The Go reader answers a `MissingCommand` itself: it reads the files
([The Go reader](/spec/05a-go-reader.md), D858). It gives `CommandFailed`
and `Internal` as they are. A manifest that cannot be read is no error: it is
in `Facts.unread`, with its line and its reason, and it gives an entry of
`notLookedFor` (D986, D1010, D1011).
The runner gives `CommandFailed` for a time-out and for a command that cannot
start or be waited for, and `Internal` for a forbidden argument or a folder
outside the tree ([The command runner](/spec/03e-command-runner.md)).

## The facts

Each fact that a reader gives has its field:

| Fact | Field |
| --- | --- |
| How it recognises its files, with no configuration (D18, D57) | `recognises` |
| The parts, and which part contains which (D31, D33) | `PartFact.name`, `PartFact.parent` |
| For each part: the role, the word of its language, the stable name, the output, the description, its place in the code (D32, D34, D36, D52, D28) | `kind`, `role`, `form`, `word`, `name`, `outputs`, `docComment`, `manifestDescription`, `code`, `span` |
| The relations "A uses B", with exact or approximate, how found, and the place (D45, D48, D28) | `UsesFact`; exact or approximate follows from `fact`; the core merges them (see the model) |
| The entry points and pages of a part, with the interface type (D33) | `entryPoints`, `pages` |
| The tags of a part (D35) | `tags` |
| What the reader did not look for (D46) | `notLookedFor` |

Four more facts let the core compute `files`: `ownFiles` (the files that
the part claims for itself), `folder` (the folder of the part, `.` for a
crate or a Go module in the root folder, or null for a part with no
folder), `folderIsDeclared` (true when the code names the folder, as a `mod`
line does, so that the folder is read also with a skipped name; D217) and `notOwned` (each file of a test, an example, a benchmark,
a build script or a copy of a published crate that the reader knows).
[The content of a part](/spec/02b-part-content.md) gives their rules, and
the files that no part owns.

A reader gives the lists of `Facts` in this order (a text sorts in byte
order; a machine value sorts in the order of its table in the model):
`parts` by `name`; `uses` by `from`, then `to`, then `fact`, then
the path of `place`, then its line (null first), where a fact with
`toName` comes after each fact with `to` of the same `from` and is sorted
by the `kind`, then the `name` of `toName`; `notOwned` in byte order;
`notLookedFor` in the order of the model. In a part, `tags` and `ownFiles`
are in byte order, `entryPoints`, `pages` and `facts` in the order of the
model, and `sharedNames` by `kind` (byte order), `name`, place path, place line. The
core sorts each list again; the order of the reader is a second guard.

A reader gives the raw text of a description, without the comment markers,
with its first line (`place`) and its last line (`lastLine`).
The core makes the text uniform and cuts the first sentence (see the model).
The core computes `exact`, the merged relations and `files`.

## Recognising files

`recognises` gets only the list of files. It must not read a file or run a
command. It is true when the list has, outside a path that the reader
skips (see "Skipped folders"):

| Reader | A file named |
| --- | --- |
| `rust` | `Cargo.toml` |
| `go` | `go.mod` |
| `wrangler` | `wrangler.toml`, `wrangler.json` or `wrangler.jsonc` |
| `js` | `package.json`, `index.html`, or a code file or a component file of [19a](/spec/19a-js-reader.md); from `0.1.0-alpha.7` also `vercel.json` ([21c](/spec/21c-jobs.md)) |
| `ruby` | the files of [27a](/spec/27a-ruby-reader.md) |
| `php` | the files of [31a](/spec/31a-php-reader.md) |
| `python` | the files of [32a](/spec/32a-python-reader.md) |

The core calls `read` only on a reader that recognises files. So a
repository with no Go code needs no `go` command (D59, D858). When no reader
recognises a file, or no reader gives a part or an entry, the core stops
with `NothingToMap` (D236).

## A relation to a part of a different reader

A reader can give a relation to a part of a different reader (D78). It
does not know that part. It gives a shared name instead of the stable name:

1. The reader that owns the part puts the shared name on the part, in
   `sharedNames`, with the place that declares it. `kind` is the machine
   value of the kind of the data store. In v0 the Wrangler reader puts one
   shared name on each data store for each entry with a binding name: for
   example `{ type: "binding", kind: "d1", name: "DB", place: { path:
   "crates/shop-api/wrangler.toml", line: 9 } }` on the D1 database that
   this Wrangler file binds with the name `DB` (see
   [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)).
2. The other reader gives a `UsesFact` with `to: null` and
   `toName: { type: "binding", kind: "d1", name: "DB" }`. In v0 the Rust
   reader does so for each binding name that the code writes as a string
   literal; the kind comes from the name of the method (see
   [The Rust reader: relations](/spec/04c-rust-relations.md)).
3. The core replaces `toName` with the stable name of each part that
   carries a shared name with the same `type`, `kind` and `name`. The
   result is a normal relation with the fact `binding`; its item of
   `found` has `name` = the `name` of `toName`. A fact whose
   shared name no part carries gives no relation and no error: the core
   adds one entry to `notLookedFor`, with the text `binding names with no
   data store in a Wrangler file` and the place of the fact.

The core does the join, also when several parts carry the same shared name
([The core](/spec/07a-core-map.md)). No reader reads the facts of another.

## Errors that stop the tool

These errors stop the tool. It writes no map, also no part of a map (D59).
The exact messages are in
[The commands: output and messages](/spec/10d-commands-output.md); each
message names the file or the command. When the hook gets such an error, it
prints one line and lets the commit pass with the old map (D73).

| Error | When |
| --- | --- |
| `ReadFailed` | A file of the tree that the reader reads itself cannot be read (for example its permissions). `message` is the message of the system. The tool gives the error `read-failed` of [The commands: output and messages](/spec/10d-commands-output.md). |
| `CommandFailed` | `go` fails for a different reason: its output is not valid JSON, it does not stop in 60 seconds, it cannot start or be waited for, or a call after the first fails. `command` is exactly `go list -m` or `go list`. `folder` is the folder of the run, relative to the root (`.` for the root). |
| `SameStableName` | Two parts get the same stable name (see [The stable names](/spec/02d-stable-names.md)). `places` holds the `code` place of each of these parts, sorted. |
| `Internal` | A defect of the tool: for example a reader asks the runner for a forbidden argument. The tool stops with the error `internal` of [The commands: output and messages](/spec/10d-commands-output.md). |
| `NothingToMap` | No reader recognises a file, or none gives a part or an entry. The core gives this error, not a reader; it has no field. |

`message` is the text that the reader file gives. When it holds the
standard error of a command, the root is already out of it: the runner
removes from the standard error that it returns (and from its own
messages) each occurrence of the absolute root of the tree followed by
`/`, and of the same root after its symbolic links are resolved (on macOS,
`/private/var/…` for `/var/…`). The readers do not do it again. So no
message holds a path of the computer.

When several readers give an error, the core reports the error of the
first reader in reader order that gave one.

## A file that cannot be parsed

A Rust or Go file with a syntax error does not stop the tool (D127):

1. The reader gives no fact from the content of that file, except the
   modules that it declares, when the reader can still find them: no
   relation, no entry point, no page, no description. The file of the Rust
   reader says how it still finds the modules
   ([The Rust reader: modules](/spec/04b-rust-modules.md)).
2. The reader gives the other facts. A part that a different file declares
   stays a part.
3. The reader adds to `notLookedFor` the entry with the text
   `files with a syntax error` and the place of the file, with a null
   line. This entry is the same for each reader. A file that a limit of
   the reader refuses (its size, its tokens or its depth, or a parse
   child that stopped on it: 03e, D163) may be valid
   code: it gives the same facts, but the entry `files too large or too deeply nested to read` instead, also the
   same for each reader.

The map then is the map of all code that the tool can read, and it says
what it could not read (D46). The result is the same on each computer, so
`check` stays exact (D69). A broken manifest is different: it stops the
tool, because the list of parts would be wrong (D127).

## The core checks the facts

Before the join, the core checks the facts of each reader. Each of these
is a defect of the reader, and the tool stops with an internal error that
names the reader:

- a stable name that two readers give;
- a kind that the reader does not declare in `kinds`, or a role or a form
  that is not the one of that kind (D217);
- a parent that is not a part, or a parent of a role that cannot contain
  the part (see the tree of parts in [The parts](/spec/02a-parts.md));
- a `UsesFact` whose `from` or `to` is not a part, or that has both or
  neither of `to` and `toName`;
- a `span` on a part that is not a part inside an app, written inside a file;
- a shared name on a part that is not a data store, or a shared name whose
  `kind` is not the kind of its part;
- the fact `binding` without `toName`, or `toName` with another fact;
- a path that is not in the list of files, in `code`, in `span`, in
  `ownFiles`, in `notOwned`, or in any `Place` (of a text, an entry point,
  a page, a `UsesFact`, a shared name or an entry of `notLookedFor`). The
  check does not apply to `folder`, because a folder is not a file.

# The rules that each reader obeys

Each reader obeys the rules of
[The rules of a reader](/spec/03g-reader-rules.md): no configuration, no
build and no network, facts only, the same facts for the same code, and
the licence.

# Outside commands

A reader can run only `go list` and `go list -m`,
through the `CommandRunner` of the core (D59, D75).
[The command runner](/spec/03e-command-runner.md) lists them and gives
the rules of each run.

The Rust and Go readers parse their files in the parse child that the
runner starts (D156, D163): `parseChannel` gives a reader its channel,
and `parseServer` its side in the child. With no channel, a reader serves
its requests itself, with the same code. A file of a request whose child
stops is a file that a limit refuses ("A file that cannot be parsed").
[The command runner](/spec/03e-command-runner.md), "The parse child",
gives the rules.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18, D57 | The files that a reader sees; Recognising files |
| D28, D46 | The facts; A file that cannot be parsed |
| D31–D36, D45, D48, D52 | The facts |
| D59, D73 | Errors that stop the tool; Outside commands (D59) |
| D69, D72, D127 | A file that cannot be parsed |
| D35 | Skipped folders |
| D74, D76 | Readers and the core; The files that a reader sees |
| D75 | Readers and the core; Outside commands |
| D78 | A relation to a part of a different reader |
| D204, D214, D217 | The boundary (`kinds`); The facts; The core checks the facts |
| D79, D106 | Readers and the core (the patterns; the rules are in the patterns file) |
| D156, D163 | The boundary (`parseChannel`, `parseServer`); Outside commands |
| D1080 | A link and a large file |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The stable names](/spec/02d-stable-names.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The patterns](/spec/03c-patterns.md)
- [The command runner](/spec/03e-command-runner.md)
- [The rules of a reader](/spec/03g-reader-rules.md)
- [The Rust reader: modules](/spec/04b-rust-modules.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The core](/spec/07a-core-map.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
