---
type: Spec
title: "ikarita v0 spec — the Go reader: entry-point patterns and what it did not look for"
description: "The three entry-point patterns of the Go reader of ikarita v0 (net/http, chi, cobra), the entries of what the Go reader did not look for, and the example repositories that the Go reader needs."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T16:53:32+09:00" }
---

This file is the third of three files on the Go reader. It specifies the
entry-point patterns of Go in v0, one section each, the entries that the Go
reader gives for "what the map did not look for", and the example
repositories that the reader needs. The words "built file", "parse",
"string literal" and "short path" are defined in
[The Go reader](/spec/05a-go-reader.md), and the tags in
[The Go reader: descriptions, relations and tags](/spec/05b-go-content.md).
The boundary of a pattern is in [The patterns](/spec/03c-patterns.md).

# Rules for each Go pattern

Each pattern is a separate small unit in the reader, with its own example
(D79, D106).

| Pattern | Library (the import that turns it on) | Gives | Example label |
| --- | --- | --- | --- |
| `net-http-route` | none: runs on each Go package | `rest` | `GET /products/{id}` |
| `chi-route` | `github.com/go-chi/chi`, or a path that starts with it and `/` | `rest` | `POST /orders` |
| `cobra-command` | `github.com/spf13/cobra` exactly (or with a major version) | `cli` | `shop import` |

- The unit of a pattern is one Go package: its built files that parse
  (see [The patterns](/spec/03c-patterns.md)). Test files, files of other
  systems, files that do not parse and files with a second package name
  are not in the unit.
- A pattern with a library runs only on a Go package that imports it in
  one of these files.
- A pattern sees the files one at a time, in the order of the unit, in at
  most two sweeps that all the patterns of the package share (see "The
  memory of the reader" in [The Go reader](/spec/05a-go-reader.md)).
  Where it needs facts of several files, it takes a small summary of each
  file in the first sweep and resolves before the second. The result is
  the same as if the pattern read the files alone, in the same order.
- The **owner** of each entry point is the Go package (a Go package has no
  part inside it). The entry point is an item in its list (D33). The
  reader adds the pattern identifier.
- The **local name** of an import in one file is its alias, when it has
  one that is not `_` or `.`. Else it is the last segment of the path; when
  that segment is a major version (`v2`, `v5`), the segment before it. So
  `net/http` is `http`, and `github.com/go-chi/chi/v5` is `chi`. A dot
  import gives no local name, so a pattern does not match its calls.
- `<pkg>.X` below means a `selector_expression` whose operand is the
  identifier of the local name of that import in the same file, and whose
  field is `X`. A type `<pkg>.T` is a `qualified_type`.
- The examples below show the word of the view in front of the label, for
  example `REST GET /products`, as in
  [The Rust reader: patterns](/spec/04d-rust-patterns.md).

## The receiver rule

The `net-http-route` and `chi-route` patterns call methods on a value. The
pattern knows that the value is a mux or a router by the text only, with
one rule. Each pattern gives a set of **types** and a set of
**constructors**:

| Pattern | Types | Constructors |
| --- | --- | --- |
| `net-http-route` | `http.ServeMux` | `http.NewServeMux` |
| `chi-route` | `chi.Router`, `chi.Mux` | `chi.NewRouter`, `chi.NewMux` |

1. A **known name** is each name in the unit that:
   - is declared with a type of the set, or a pointer `*` to it: a
     parameter, a named result, a `var` name or a struct field;
   - is on the left side of `:=`, `=` or `var … =`, where the value at the
     same position is a call of a constructor, `&T{…}` or `new(T)` for a
     type T of the set, or a call `f(…)` of a function of the unit whose
     first result type is a type of the set (or a pointer to it).
2. A receiver **is a known value** when it is an identifier that is a
   known name, or a selector `a.b` (any depth) whose last field is a known
   name. For `net-http-route`, `http.DefaultServeMux` is also a known
   value. For `chi-route`, a call `<known value>.With(…)` is also a known
   value.
3. The names are collected for the whole unit, not for one function. Two
   values with the same name in two functions of one package are one
   name. This is simple, and rarely wrong in real code. Each file gives a
   summary: its functions whose first result type is a type of the set,
   its known names, and each name whose value is a call `f(…)`; the call
   gives a known name when `f` is one of the functions of the unit.

## The pattern of a route

A Go 1.22 pattern of `net/http` has the form `[METHOD ][HOST]/[PATH]`.
The reader reads the value of a string literal in these steps:

1. When the value has a space or a tab, the method is the text before the
   first one, and the rest is the text after it, without spaces and tabs
   at its start. Else the method is empty and the rest is the value.
2. When the rest has no `/`, the pattern cannot be read.
3. The label is `<METHOD> <rest>`: the method as written, or `ANY` when it
   is empty. The host stays in the label, before the path.

# net/http routes

**Matches:** a `call_expression` with two arguments whose function is:

- `http.HandleFunc` or `http.Handle` (the package functions);
- `<receiver>.HandleFunc` or `<receiver>.Handle`, where the receiver is a
  known value (the receiver rule, with the types of `net-http-route`).

The first argument is the pattern. When it is a string literal, read it
with "The pattern of a route". The **place** is the line of the first
argument. **Interface type:** `rest`.

**Does not match:** a pattern that is not a string literal, or that cannot
be read: no entry point, and the entry `net/http route patterns that the
map cannot read` with the place of the first argument. A method call on a
mux that the receiver rule does not know (a mux from a map, from a method
call, from a different package): no entry point; the fixed entry for
`net/http` says so. The method `HEAD`, which Go adds to each `GET`, is not
listed.

```go
package api

import "net/http"

func Routes(mux *http.ServeMux) {
	mux.HandleFunc("GET /products/{id}", showProduct)
	mux.Handle("/static/", files)
}

func init() { http.HandleFunc("example.com/health", health) }
```

Gives, owned by the Go package: `REST ANY /static/`,
`REST ANY example.com/health`, `REST GET /products/{id}`.

# chi routes

**Matches:** a `call_expression` whose function is `<receiver>.<method>`,
where the receiver is a known value (the receiver rule, with the types of
`chi-route`):

| Method | Arguments | Method of the label | Pattern |
| --- | --- | --- | --- |
| `Get`, `Post`, `Put`, `Delete`, `Patch`, `Head`, `Options`, `Connect`, `Trace` | 2 | the method name in capitals | argument 1 |
| `Method`, `MethodFunc` | 3 | the string literal of argument 1, in capitals | argument 2 |
| `Handle`, `HandleFunc` | 2 | the text before the first space or tab of argument 1, in capitals; `ANY` when there is none | the rest of argument 1, without spaces and tabs at its start |

1. The pattern must be a string literal that starts with `/` (chi refuses
   other patterns). For `Method` and `MethodFunc`, argument 1 must be a
   string literal.
2. **Prefixes.** The prefix of a route is the first argument of each call
   `<known value>.Route(<prefix>, <x>)` and `<known value>.Mount(<prefix>,
   <x>)` whose second argument `<x>` contains the route call in its syntax
   tree, from the outside in. Remove one `/` at the end of each prefix,
   join the prefixes, and add the pattern. A pattern `/` under a prefix
   gives only the prefix, or `/` when the joined prefix is empty.
3. `Group(func(r chi.Router) { … })` adds no prefix. The routes inside it
   are found as each other route.
4. `Mount` and `Route` give no entry point themselves.
5. **Label:** `<METHOD> <full path>`, with the path as written (also
   `{id}` and `*`). **Place:** the line of the pattern argument.
   **Interface type:** `rest`.

**Does not match:** a pattern, a prefix or a method that is not a string
literal, or a pattern that does not start with `/`: no entry point for
that call (for a prefix: the routes inside stay, with no part of that
prefix), and the entry `chi route patterns that the map cannot read` with
the place of that argument. A router that comes to `Mount` or `Route` from
a variable or a function call is not joined: its routes are found where
they are written, with no prefix, as for the Axum `.nest`. The fixed entry
for chi says so. A known limit: a receiver that is a call of a constructor
(`chi.NewRouter().Route(…)`) is not a known value, so neither its routes
nor its prefix are read.

```go
func Router(svc *Service) chi.Router {
	r := chi.NewRouter()
	r.Get("/products", svc.list)
	r.Route("/orders", func(r chi.Router) {
		r.Post("/", svc.create)
		r.With(auth).Get("/{id}", svc.show)
		r.Method("delete", "/{id}", svc.cancel)
	})
	r.Group(func(r chi.Router) { r.Handle("/metrics", metrics) })
	r.Mount("/admin", adminRouter())
	return r
}
```

Gives `REST ANY /metrics`, `REST DELETE /orders/{id}`,
`REST GET /orders/{id}`, `REST GET /products`, `REST POST /orders`. The
routes of `adminRouter()` are found in that function, with no prefix
`/admin`.

# cobra commands

**Matches:** each `composite_literal` of the type `cobra.Command`, with or
without `&`. Each such literal is one **command**.

1. **The name.** The value of the field `Use` of the literal (a
   `keyed_element`) is a string literal.
   The name is its text up to the first space (as cobra does). A command
   with no `Use`, a `Use` that is not a string literal, or an empty name
   has no name.
2. **Where a command is bound.** In the unit:
   - a package-level `var x = &cobra.Command{…}` binds the name `x`;
   - a function declaration F with no receiver and the one result
     `*cobra.Command` is a **constructor**. Its command is the value of
     its first `return` statement that is a command literal, or a local
     name bound to one;
   - inside one function (a function declaration with the function
     literals in it), `x := <command>`, `x = <command>` and
     `var x = <command>` bind the local name `x`, where `<command>` is a
     command literal or a call of a constructor.
3. **To resolve an expression** to a command: a command literal (or `&` of
   it) is that command; an identifier `x` or `&x` is the local name `x` of
   the same function, else the package-level name `x`; a call `F(…)` of a
   constructor is the command of F. Each other expression (a field, a
   method call, a call into a different package, `cmds...`) cannot be
   resolved.
4. **The tree.** For each call `<parent>.AddCommand(<child>, …)`: resolve
   the parent and each child. Each resolved pair is one **step** of the
   tree, from the parent to the child. Each child that cannot be
   resolved, or each child of a parent that cannot be resolved, gives the
   entry `cobra subcommands that the map does not find` with the place of
   that argument.
5. **The roots** are the commands that are the child of no step.
6. From each root, walk the steps depth first. The **path** of a command
   is the names from the root to it. Stop at a command that is already on
   the path. A command that has no name ends the walk, with the entry
   `cobra commands whose Use is not a string literal` at the line of its
   literal; the commands below it are not listed.
7. **An entry point** is each command on a path, except a command that has
   at least one step to a child and no field `Run` or `RunE` in its
   literal. A command added to two parents gives two entry points.

**Label:** the names of the path with one space between them, with no
arguments and no options (see
[The content of a part](/spec/02b-part-content.md)). **Place:** the line
of the field `Use`. **Interface type:** `cli`.

**Does not match:** commands that are joined across Go packages are not
joined in v0. A command that a different Go package adds is a root in its
own package, so it is listed alone with its own name, and the
`AddCommand` call gives the entry above. A `Run` that is set after the
literal (`cmd.Run = …`) is not seen.

```go
// cmd/shop/main.go
package main

import "github.com/spf13/cobra"

var rootCmd = &cobra.Command{Use: "shop", Short: "Runs the tools of the shop"}
var ordersCmd = &cobra.Command{Use: "orders"}

func main() {
	rootCmd.AddCommand(newImportCmd(), ordersCmd)
	ordersCmd.AddCommand(&cobra.Command{Use: "export [--since date]", RunE: export})
	_ = rootCmd.Execute()
}

// cmd/shop/import.go
func newImportCmd() *cobra.Command {
	cmd := &cobra.Command{Use: "import <file>", Args: cobra.ExactArgs(1), RunE: runImport}
	return cmd
}
```

Gives, owned by `go-package:cmd/shop`: `CLI shop import` and
`CLI shop orders export`. `shop` and `shop orders` have subcommands and no
`Run`, so they are not entry points.

# UTCP and MCP

v0 has no pattern for UTCP and MCP in Go (D106). The general entries
`UTCP entry points` and `entry points of frameworks with no pattern` of
[The content of a part](/spec/02b-part-content.md) cover them. The tags
`mcp-go`, `modelcontextprotocol/go-sdk` and `go-utcp` still show that a
package uses such a library.

# What the Go reader did not look for

The reader gives these entries (D46), only when it found at least one Go
module. The general entries are in
[The content of a part](/spec/02b-part-content.md); the Go reader does not
give them. The order is that of the model: by text, then by place.

| When | `text` | `place` |
| --- | --- | --- |
| a Go module exists | `Go code that build constraints exclude for linux/amd64` | null |
| a Go module exists | `Go imports that a replace directive sends to a different module` | null |
| a Go module exists | `net/http routes on a mux that the map does not know by its type or its constructor` | null |
| a Go module exists | `static folders of Go code in a library other than net/http, Gin, Echo and Fiber` | null |
| a Go package imports chi | `chi routes in a router that Mount or Route gets from a variable or a function` | null |
| a Go package imports cobra | `cobra command trees across Go packages` | null |
| each case | `files with a syntax error` | the file, line null |
| each file that a limit refuses (05a) | `files too large or too deeply nested to read` | the file, line null |
| each folder of a Go module with a non-test Go file of the list and no Go package | `Go code that build constraints exclude for linux/amd64` | its first such file in byte order, line null |
| each folder of a package that `go` gives with no file list (a folder that `go` refuses as a package, for example a name with a space) | `Go folders that go refuses as packages` | its first Go file in byte order, line null; this folder gets no entry `Go code that build constraints exclude for linux/amd64` |
| each built file with a second package name | `Go files with a second package name in one folder` | the file, line null |
| each import of an ambiguous path | `Go imports of a path that two Go modules of the repository give` | the `import_spec` |
| each case | `net/http route patterns that the map cannot read` | the argument |
| each case | `chi route patterns that the map cannot read` | the argument |
| each case | `cobra subcommands that the map does not find` | the argument |
| each case | `cobra commands whose Use is not a string literal` | the literal |
| each file | the four entries of the folders of [28a](/spec/28a-content-and-static-folders.md) | the first call |

For the folder case, the reader looks at each file of the list whose name
ends in `.go` and not in `_test.go`, and does not start with `.` or `_`,
inside the module folder, not inside a nested Go module, and not in a
skipped path (see [The Go reader](/spec/05a-go-reader.md)). When its
folder is not the folder of a Go package, that folder gets the entry.

# The example repositories of this reader

Each is a small, made-up repository with its expected map data (D77, D79).
[Example repositories](/spec/03b-example-repositories.md) specifies their
form, and it and [The smaller examples](/spec/03d-small-examples.md) hold
the complete list. The Go reader needs these examples of that list:

- `example-shop` (`tools/sync`) and `example-fleet` (`tools/importer`,
  `tools/loadgen`);
- `go-root-module`, `go-nested-modules`, `go-test-only-package`,
  `go-descriptions`, `go-broken-manifest`, `go-build-constraints`,
  `go-skipped-folders`, `go-imports`, `go-syntax-error`,
  `go-two-package-names`, `go-module-no-packages`, `go-tags`, and
  `mixed-root-folder`;
- one example for each pattern: `go-pattern-net-http-route`,
  `go-pattern-chi-route`, `go-pattern-cobra-command`.

A `go` directive newer than the installed `go` is not an example, and a
test with a `PATH` that has no `go` checks the message of a missing `go`
(see [The smaller examples](/spec/03d-small-examples.md)).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D33 | Rules for each Go pattern (entry points are lists) |
| D46 | What the Go reader did not look for |
| D77 | The example repositories of this reader |
| D79 | Rules for each Go pattern; each pattern |
| D106 | Rules for each Go pattern; UTCP and MCP |

# Related

- [The Go reader](/spec/05a-go-reader.md)
- [The Go reader: descriptions, relations and tags](/spec/05b-go-content.md)
- [The content of a part](/spec/02b-part-content.md)
- [The patterns](/spec/03c-patterns.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The Rust reader: patterns](/spec/04d-rust-patterns.md)
