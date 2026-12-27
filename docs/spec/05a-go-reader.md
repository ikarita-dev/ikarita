---
type: Spec
title: "ikarita v0 spec — the Go reader: files, go, Go modules and Go packages"
description: "How the Go reader of ikarita v0 finds the Go modules, runs the go command, makes the Go module and Go package parts, gives the files of each part, and keeps its facts the same on each computer."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T22:26:31+09:00" }
---

This file is the first of three files on the Go reader. It specifies how
the reader finds its files, the calls of `go`, the Go modules and Go
packages with their outputs and files, a file that does not parse, and the
rules of sameness.
[The Go reader: descriptions, relations and tags](/spec/05b-go-content.md)
and [The Go reader: patterns](/spec/05c-go-patterns.md) specify the rest:
the entry-point patterns, the entries of "what the map did not look for"
and the example repositories that this reader needs.

These files do not specify the reader boundary, the shape of a fact or the
map data. [The reader boundary](/spec/03a-reader-boundary.md),
[The parts](/spec/02a-parts.md), [The stable names](/spec/02d-stable-names.md)
and [The content of a part](/spec/02b-part-content.md) specify them. The
core joins, sorts and draws (D76).

# Rules for the whole reader

- The reader identifier is `go`. It reads only the files of the list that
  the core gives (see [The reader boundary](/spec/03a-reader-boundary.md)).
  When `go` reports a file that is not in the list (for example a file
  that git ignores), the reader drops it.
- It never builds the code, never uses the network and writes no file
  (D59). The only program that it runs is `go`, through the command
  runner of the core, with the two calls below (D56).
- It parses Go files with the crate `tree-sitter-go` (version 0.25, licence
  MIT) and the crate `tree-sitter` (licence MIT). Reasons: `go list` gives
  no line of an import and only the first sentence of a doc comment; the
  patterns need a full syntax tree; the parser is Rust code inside the
  binary (D75), needs no Go toolchain, and gives a tree also for a file
  with an error. The tree-sitter node names in these files are the names
  of that grammar (`import_spec`, `call_expression`, `composite_literal`,
  …).
- A parse is a parse only: no type-check (D25).
- The reader parses the files and runs the patterns in its parse child
  (see "The parse child"), on a thread with a
  stack of 256 MiB of virtual memory (see also "The memory of the
  reader"). tree-sitter parses with a stack of
  its own, and the reader walks a tree with a cursor, not by recursion, so
  the large stack is only a margin for the code of the libraries.
- A file **does not parse** when it is larger than 8 MiB (the reader does
  not read it), when it has more than **2 000 000** tokens, when it is not
  valid UTF-8, or when the root node of its tree has an error
  (`has_error()`). tree-sitter needs 300 to 600 bytes of memory for each
  token of a file of short tokens, so the reader counts the leaves of
  the tree before the parse, with a linear scan. The scan does not skip
  comments and strings: the recovery of tree-sitter from an error can
  read their text as code. A word that starts with a letter or `_` is
  one; a number of a plain form (`0x1f`, `0b101`, `017`, `42`, `1e9`)
  is one, each other word that starts with a digit at most 3 and 2 more
  for each `i` (`0b12a` is `0b1`, `2`, `a`); a character that is not
  ASCII is one; a `"` or a back quote is two (a string of spaces is
  three leaves); a `\` and the word after it count the larger of an
  escape sequence and the rest of the word, and of the `\` and the whole
  word (a `'` one more): a valid escape sequence (`\x1f`, `\u00e9`,
  `\101`, `\n`) is one leaf in a string and two outside a string (in
  the recovery from an error), so it counts two, and a file of
  go-bindata up to about 4 MiB passes; each other byte that is not a space is one
  (`a.b` is three; `<<=` counts three). The count can be too high, never
  lower than the leaves that have text: a test compares it with the
  leaves of tree-sitter on random strings, runes and text with errors.
  The leaves with no text that the recovery adds are fewer than the
  count. No file of 19 109 Go files (the library of Go 1.27 and a module
  cache) passes the limit; the largest count is 1 627 685. Such a file
  gives no fact
  from its content (see "A file that does not parse").
- "Byte order" is the order of the UTF-8 bytes. A line number starts at 1.
- A **string literal** is an `interpreted_string_literal` or a
  `raw_string_literal`. Its value is decoded by the rules of Go (for
  example `\t`, `\"`, `\x41`, `é`). Any other expression, also a
  constant name or a `+` of two literals, is not a string literal.

# How the reader finds its files

The reader finds the Go modules itself (D18).

1. A **candidate** is each file with the exact name `go.mod` in the list,
   except a file in a skipped folder (see "Skipped folders" in
   [The reader boundary](/spec/03a-reader-boundary.md)) and a file with a
   folder in its path whose name starts with `_`, which the Go reader also
   skips, as `go` does in `./...`. Reason: these folders hold copies of
   third-party code, test data, build output and examples (D35). A path
   that the Go reader skips is a **skipped path** in these files.
2. When there is no candidate, the reader gives no fact and does not run
   `go` (D59).
3. Each candidate is one **Go module**. The **module folder** is the folder
   of its `go.mod`. The reader handles the Go modules in byte order of the
   path of their `go.mod`.

These cases follow:

| Case | Result |
| --- | --- |
| `go.mod` in the root folder | The Go module `go-module:.`. |
| A Go module inside the folder of a different Go module (nested) | Two Go modules, both on level 1 (D31). `go list ./...` of the outer one does not enter the folder of the inner one, so each package belongs to the Go module of the nearest `go.mod` above it. |
| `go.work` | Not read. The runner sets `GOWORK=off`, so each Go module is read alone, with only its own `go.mod`. An import of a package of a different Go module of the repository is still a relation (see [the relations](/spec/05b-go-content.md)); `go` reports it as an error, which the reader ignores. The `go.work` file belongs to a part by the folder rule of the core. |
| A `vendor` or `testdata` folder | Not read: `./...` skips it, and `GOFLAGS=-mod=readonly` makes `go` use the module cache, not `vendor`. No part owns its files (see [The content of a part](/spec/02b-part-content.md)). |
| A folder whose name starts with `.` or `_` | Not read: `./...` skips it. No part. |
| A `node_modules` or `target` folder | `./...` enters it, but it is a skipped path: the reader ignores each package in it (step 4 of the next section). No part owns its files. |
| A `go.mod` in a skipped path | Not a Go module (step 1). |

# The calls of go

For each Go module, the reader runs exactly these two commands, in this
order, through the command runner. The working folder is the module folder.
The runner sets the environment variables and the time limit of 60 seconds
for each run (see [The command runner](/spec/03e-command-runner.md)). The
reader sets no variable itself.

```text
go list -m -json
go list -e -find -json=ImportPath,Name,GoFiles,CgoFiles,IgnoredGoFiles,TestGoFiles,XTestGoFiles ./...
```

1. The first call gives one JSON object. The reader uses only `Path`, the
   **module path**. When the call ends with a code that is not 0, or
   `Path` is missing or empty, `go` refuses the `go.mod` (see "A go.mod
   that go refuses").
2. The second call gives a **stream of JSON objects**, one for each
   package, one after the other, not one JSON array. The reader reads them
   one by one until the end of the output. An empty output is a Go module
   with no package; `go` then prints a warning on standard error and ends
   with 0, which is not an error. When the call ends with a code that is
   not 0, or an object is not valid JSON, the reader fails with
   `CommandFailed`.
3. The reader uses only the seven fields of the call. A missing field is
   an empty value. The field list keeps each absolute path of the computer
   (`Dir`, `Root`, `Target`, `Module.Dir`) out of the output. `-find`
   stops `go` from reading the sources of the imports, for example of a
   `replace` target outside the tree; measured with go 1.27.2, it gives
   the same seven fields and `Error` for each example of this reader.
4. The **short path** of a package is its `ImportPath` without the module
   path and the `/` after it, or `.` when `ImportPath` is the module path.
   An object whose `ImportPath` does not start with the module path is
   ignored. The **package folder** is the module folder joined with the
   short path (`.` joined with a path is that path). An object whose
   package folder is in a skipped path is ignored.
5. Each name in the five file lists is a file name in the package folder.

What these calls do, measured with go 1.27.2 on macOS with this
environment, in a temporary module:

- They build nothing, use no network and write no file in the tree: no
  `go.sum`, and no change of `go.mod`, also when `go.mod` is not tidy.
- A `require` of a module that is not in the module cache, or an import
  that no `require` gives: the call ends with 0. The package is still in
  the output with its `GoFiles` and its imports. `go` adds `DepsErrors`
  and `Incomplete`; the reader does not read them.
- A syntax error after the imports of a file: `go list` does not see it
  (it reads only the package clause and the imports). A syntax error in
  the imports or the package clause: the package is still in the output,
  with the file in `GoFiles` and in `InvalidGoFiles`, and with `Error`.
- A `go` directive newer than the installed `go` (for example `go 1.99`):
  both calls end with 1 and the message
  `go: go.mod requires go >= 1.99 (running go 1.27.2; GOTOOLCHAIN=local)`.
  So the reader reads the packages from the files (see "When go cannot
  answer"). A `toolchain` line alone gives no error.
- A folder with only `_test.go` files: in the output, with only
  `TestGoFiles` or `XTestGoFiles`.
- `x_darwin.go` and a file with `//go:build ignore` are in
  `IgnoredGoFiles`. A file with `import "C"` is in `CgoFiles`, because
  the runner sets `CGO_ENABLED=1`, and `go list` runs no C compiler for
  it. A folder in which build constraints exclude each Go file is not in
  the output of `./...`.
- A folder that `go` refuses as a package (a name with a space): in the
  output with `ImportPath` and `Error`, and with no file list.
- The output is sorted by `ImportPath`. The reader does not rely on this.

## When go cannot answer

`go` cannot answer when there is no `go` on the `PATH`, and when the
installed `go` is older than the Go of the `go.mod` (D858). The reader
then makes the parts from the files alone. It downloads nothing, and it
never tries a newer `go` by itself: the runner keeps `GOTOOLCHAIN=local`.
Such a computer is common: the usual `go` of a person downloads the newer
version by itself, so the person does not see that the installed one is
older.

`go` is too old when a call fails and its message has one of these texts:
`requires go >= `; `invalid go version '` (a `go` before 1.21 and a version
with three numbers); `unknown directive: ` with a word that a newer Go
added (`toolchain`, `godebug`, `tool`, `ignore`). The next two sections
say what each other failure does.

The reader reads the `go.mod`: the path of `module`, the version of `go`,
the folders of `ignore`. When the file has a line with an unknown first
word, a block with no end, or no module path, it can be broken: see the
next section. Else it makes the list that `go list` gives:

- Each folder of the module with a `.go` file of the list is a package. A
  skipped path, a folder of an inner Go module and a folder of `ignore`
  give none.
- The name of a file (`x_darwin.go`, `x_linux_arm64.go`), its line
  `//go:build` and its lines `// +build` say if `go` builds it for
  `linux/amd64`, with the rules of the package `go/build`. The tags
  `linux`, `amd64`, `unix`, `cgo`, `gc`, `amd64.v1` and each `go1.<n>` are
  on; each other tag is off.
- The first file with a package clause gives the name of the package.
- A folder whose name no import path can have is a refused folder.

**The map is the same with and without `go`**, so the map of an old
computer and the check of the CI agree. Tests compare the facts of the two
ways for each example with a `go.mod`, and for a module with each case of
"What these calls do"; five public Go web apps gave the same map data on
2026-12-25. Two differences stay possible: a file with a `go1.<n>` tag
newer than the installed `go` is built here and not there, and a file that
git ignores can give its package name to `go`.

The map itself has no line about this, because a line that depends on the
computer would make `ikarita check` fail on the next one. The commands
`map`, `check`, `open` and `share` print the warning `read-from-files`
([The commands: output and messages](/spec/10d-commands-output.md)).

## A go.mod that go refuses

(D1010) One broken `go.mod` never stops the map of the repository. It takes
only its own module, with its packages: the other modules, and the parts of
the other languages, stay. The same is true for a `go.mod` that can be
broken when there is no `go`, or a `go` that is too old.

- **On the map:** the entry `go.mod files that cannot be read` with the
  file. Its line is the first line that the reader of this file finds wrong,
  else null. It is never a line of `go`: the map must be the same on a
  computer with no `go`.
- **To the person:** the warning `manifest-unread` or `descriptions-kept`
  ([10d](/spec/10d-commands-output.md)), with the line and the reason of
  `go` (`go.mod:5: unknown directive: requirez`), else the ones of this
  reader.
- **The descriptions** of its parts stay (29a, "A file that ikarita cannot
  read").

One difference stays possible: `go` can refuse a value that this reader does
not check (a version of a dependency). A computer with no `go` then gives
the module, and a computer with `go` gives the entry.

## When a call of go fails

When `go list` fails for another reason than the `go.mod`, the tool stops
with `CommandFailed` and writes no partial map (D59). `message` is the
standard error of `go`, as the runner returns it: the runner already removed
the absolute root of the tree, also in its resolved form (on macOS `go` can
write `/private/var/…` for `/var/…`), so the reader does not do it again (see
[The command runner](/spec/03e-command-runner.md)). `command` is `go list`
and `folder` is the module folder, relative to the root. The tool prints the
line of [The commands: output and messages](/spec/10d-commands-output.md)
(code `command-failed`), with the lines of `message` as detail lines.

# Go modules

Each Go module is one part (D31, D33).

| Field | Value |
| --- | --- |
| kind | `go-module` |
| stable name | `go-module:<module folder>` (see [The stable names](/spec/02d-stable-names.md)) |
| label | the module folder; for the root folder, the module path (D31) |
| parent | none (level 1) |
| outputs | none (an empty list) |
| `code` | the `go.mod`, line null |
| `span` | null |
| tags, entry points, pages, facts | none |
| `docComment` | the `docComment` of its root package, the package whose short path is `.`; null when it has no root package (D112) |

# Go packages

Each package of a Go module that has at least one **built file** is one
part (D31). The files of one package, each only when it is in the list of
files:

| Name | Files |
| --- | --- |
| built files | the names in `GoFiles` and `CgoFiles` |
| files of other systems | the names in `IgnoredGoFiles` that do not end in `_test.go` |
| test files | the names in `TestGoFiles` and `XTestGoFiles`, and the names in `IgnoredGoFiles` that end in `_test.go` |

| Field | Value |
| --- | --- |
| kind | `go-package` |
| stable name | `go-package:<package folder>` (see [The stable names](/spec/02d-stable-names.md)) |
| label | the short path; `.` for the root package |
| parent | its Go module; all packages of a Go module are one flat list (D31) |
| outputs | `["binary"]` when `Name` is `main`, else `["library"]`, also when `Name` is empty (D36) |
| `code` | the first file that gives the package doc comment (see [the descriptions](/spec/05b-go-content.md)); else the first built file in byte order; line null |
| `span` | null |

These cases follow:

- `cmd/<name>` with `package main` is a `binary`; `internal/…` is a
  normal package. The short path shows both (D31).
- A folder with only test files is not a part (D35). Its test files are
  in `notOwned`.
- A `_test.go` file and an external test package (`package x_test`) are
  not parts. Their files are in `notOwned`. Their imports are not
  relations.
- A folder in which build constraints exclude each Go file (only
  `x_darwin.go`, only `//go:build ignore`) is not in the
  output of `go`, so it is not a part. The reader gives an entry in
  `notLookedFor` (see [the patterns](/spec/05c-go-patterns.md)).
- A folder with two package names is an error of Go; `go list` gives the
  name of the first file in `Name`. The package is still a part, with
  that name. Each built file whose package clause has a different name
  gives no fact from its content, and an entry in `notLookedFor`. A name
  that ends in `_test` is never in a built file.
- A package in a nested Go module belongs to that Go module.

# The files of each part

The reader gives only `ownFiles`, `folder` and `notOwned`; the core
computes `files` (see [The content of a part](/spec/02b-part-content.md)).

| Part | `ownFiles` | `folder` |
| --- | --- | --- |
| Go module | its `go.mod` (never `go.sum`, which no part owns) | the module folder |
| Go package | its built files and its files of other systems | the package folder |

`notOwned` holds, for each Go module, and only files of the list, the test
files of each package in the output of `go`, also of a folder with only
test files. No part owns a file in a skipped folder (`vendor`,
`testdata`, …), by the rule of
[The content of a part](/spec/02b-part-content.md).

The files of other systems belong to their package, so a change in
`x_darwin.go` makes the package "changed". Their imports and their
content give no fact.

# A file that does not parse

A built file that does not parse (see the reader boundary):

1. stays in `ownFiles`, and its package stays a part, with the `Name` and
   the file lists that `go list -e` still gives;
2. gives no relation, no tag, no entry point and no description;
3. gives the entry `files with a syntax error` with the place of the file
   and a null line (D46); a file that a limit refuses (larger than 8 MiB,
   or more than 2 000 000 tokens, or a file that stops its parse child:
   see "The parse child") may be valid Go, so it gives instead the
   entry `files too large or too deeply nested to read`, with the place of the file and a null line.

A `go.mod` over 10 000 000 bytes is not read, and the reader does not call `go`
for it, which would read it too: its module is not on the map, and
`manifest-unread` says why (D1080).

A package whose built files all do not parse is still a part, with no
description and the `code` of its first built file.

# The memory of the reader

A syntax tree of tree-sitter needs 300 to 600 bytes for each token, so a
hostile file of 2 000 000 tokens needs about 700 MB. The peak memory of
the reader depends on the largest file, not on the sum of the files of a
package:

- The reader parses one built file at a time and takes its facts (the
  package clause, the imports, the doc comment) as plain data.
- The patterns of a package (05c) visit the files in at most **two
  sweeps**, in the order of the unit. Each sweep goes over the files one
  time and gives each syntax tree to each pattern that needs the sweep;
  between the sweeps a pattern resolves what it took from the files (the
  functions and constructors of cobra). The first sweep runs while the reader reads the files, on each
  tree that it holds, for each pattern, before the reader knows which
  patterns the package turns on; the second sweep runs after the read.
- The reader keeps the syntax trees of the files of a package, at most
  **1 000 000** tokens of them in all, counted as in "Rules for the whole
  reader" (half of the limit of tokens of one file). A file past the
  budget is read and parsed one more time, for the second sweep. So a
  file is parsed at most two times, whatever the number of patterns. A
  kept tree is dropped after its visit in the second sweep.

So the peak memory is about the kept trees plus one file: at most about
1.5 times the memory of the largest file, for any number of files. This
memory is in the parse child (next section), which gives it back when
it ends; the reader itself keeps only the facts of each package. Tests
check the budget of the kept trees, and how many times the sweeps parse
a file. Real packages stay inside the budget, so each of their files is
parsed one time.

# The parse child

The reader parses the Go files and runs the patterns in its parse child
([the command runner](/spec/03e-command-runner.md), "The parse child";
D156, D163), one request for each Go package with at least one built
file, in the order of the packages:

- **The request** is `{"name": <the Name of the package>, "files":
  [[<path>, <refused>], …]}`: the built files in their order, each with
  true when the reader already counts it as refused (below). The time
  limit of the request is 60 seconds for each file that is not refused.
- **The child** reads and parses the files that are not refused, one at
  a time, as the sections above say, runs the patterns of 05c on the
  package, and gives the reply. A refused file is not read: it is a file
  that a limit refuses. Its work is the sum of the counts of tokens of
  the files that it read.
- **The reply** holds the files that parse and have the name of the
  package with their facts (the package clause, the imports, the doc
  comment), the files that do not parse, the files that a limit refuses,
  the files with a second package name, the entry points of the patterns
  and the entries of the patterns. A file that cannot be read gives the
  error `ReadFailed` in the reply, and the reader stops with it, as
  before.
- **When the child stops on a package** (two stops, or one at the time
  limit), only the files of that package are lost, and the reader first
  finds which ones: for a package of one file, the file is refused. Else
  the reader sends each built file alone, as a package of one file; each
  file whose request stops is refused. Then it sends the package again,
  with those files refused. When that request stops too, each built file
  of the package is refused. A refused file gives the entry `files too
  large or too deeply nested to read` ("A file that does not parse"), and
  the map goes on (D163).

With no parse child (a program that calls the library, the tests of the
crate), the reader serves the same requests itself, with the same code,
and gives the same facts.

# Sameness

The same tree gives the same facts on each computer (D69, D72).

- `GOOS=linux`, `GOARCH=amd64` and `CGO_ENABLED=1` are fixed by the
  runner. So the set of built files is the same on macOS and on Linux. A
  file of other systems belongs to its package, but its imports and its
  entry points are not on the map, and one entry says so (D137).
- No fact holds an absolute path, `Dir`, `Root`, `Target`, the version of
  `go`, a value of the environment or of `go env`.
- The reader gives each list in the order of "The facts" in
  [The reader boundary](/spec/03a-reader-boundary.md). The order of the
  output of `go` has no effect.
- Known limit: a file with a constraint `//go:build go1.N` is a built file
  only when the installed `go` has version 1.N or later. Two computers
  with different versions of `go` can give a different map for such a
  file.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18 | How the reader finds its files |
| D25 | Rules for the whole reader |
| D31 | Go modules; Go packages |
| D33 | Go modules; Go packages |
| D35 | How the reader finds its files; Go packages; The files of each part |
| D36 | Go packages (outputs) |
| D46 | A file that does not parse |
| D56 | The calls of go |
| D59 | Rules for the whole reader; The calls of go; When go is missing |
| D1010 | A go.mod that go refuses |
| D69, D72 | Sameness |
| D75, D76 | Rules for the whole reader |
| D112 | Go modules |
| D137 | Sameness |
| D156, D163 | Rules for the whole reader; A file that does not parse; The parse child |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The stable names](/spec/02d-stable-names.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The patterns](/spec/03c-patterns.md)
- [The Go reader: descriptions, relations and tags](/spec/05b-go-content.md)
- [The Go reader: patterns](/spec/05c-go-patterns.md)
- [The command runner](/spec/03e-command-runner.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
