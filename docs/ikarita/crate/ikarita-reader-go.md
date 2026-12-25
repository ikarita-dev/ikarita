---
type: Part
title: "crate ikarita-reader-go"
description: "The Go reader: modules, packages, imports and patterns of a Go repository."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-go`

# crate `ikarita-reader-go`

- Kind: crate
- Output: library
- Code: [`crates/reader-go/src/lib.rs`](../../../crates/reader-go/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The Go reader: modules, packages, imports and patterns of a Go repository.

The doc comment:

> The Go reader: modules, packages, imports and patterns of a Go repository.
>
> It finds the Go modules (05a), runs `go list -m` and `go list` for each
> through the command runner, parses the built files with tree-sitter,
> and gives the parts, their descriptions and tags, the relations of the
> imports and what it did not look for (05b, 05c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 33 relations of parts inside · [`crates/reader-go/Cargo.toml:11`](../../../crates/reader-go/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 1 relation of a part inside · [`Cargo.toml:81`](../../../Cargo.toml#L81)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_go("crate ikarita-reader-go · library"):::this
  crate__ikarita --> crate__ikarita_reader_go
  crate__ikarita_reader_go --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 24 parts inside, 1 related part outside and 71 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::address`](ikarita-reader-go/address.md) · The addresses of one Go file (22a, D301 to D305): each string literal that is no import and no struct tag; the request calls (`Get`, `Post`, `NewRequest`, `Dial`, …) and the field `BaseURL` of a composite literal, with the head of their values through `+`, `fmt.Sprintf`, a call and the `const`, `var` and `:=` of the same function or file, at most 4 names. · uses 3, used by 2
- [module `ikarita-reader-go::comments`](ikarita-reader-go/comments.md) · The comments of a Go file (29a, D595), from the tree of its parse. · uses 2, used by 0
- [module `ikarita-reader-go::entries`](ikarita-reader-go/entries.md) · What the Go reader did not look for (05c, "What the Go reader did not look for"; 05a, "Go packages", "A file that does not parse" and "Sameness"), except the entries of the cases of a pattern, which come with the patterns. · uses 9, used by 0

### Row 2

- [module `ikarita-reader-go::parse`](ikarita-reader-go/parse.md) · The parse of one Go file with `tree-sitter-go` (05a, "Rules for the whole reader"): a parse only, with no type-check. · uses 7, used by 6

### Row 3

- [module `ikarita-reader-go::env`](ikarita-reader-go/env.md) · The environment variables that a Go file reads with a fixed name (21a, "VariableFact"): `os.Getenv` and `os.LookupEnv` with a string literal, through the name of the import of `"os"`. · uses 3, used by 1
- [module `ikarita-reader-go::folders`](ikarita-reader-go/folders.md) · The folders that one Go file reads or serves (28a, "The second release"): the calls of `os`, `io/ioutil` and `path/filepath`, `//go:embed`, and the static folders of `net/http`, Gin, Echo and Fiber, with the path where the code serves each one. · uses 8, used by 1
- [module `ikarita-reader-go::request`](ikarita-reader-go/request.md) · The path of a request in a Go app (33e): the routes of the Go libraries with their joined prefixes, and the steps from each handler to the functions, the templates, the scripts and the tables that it can reach. · uses 4, used by 3

### Row 4

- [module `ikarita-reader-go::package`](ikarita-reader-go/package.md) · The parts of the Go reader (05a, "Go modules", "Go packages", "The files of each part", "A file that does not parse"; 05b, "Descriptions" and "Tags"). · uses 8, used by 7
- [module `ikarita-reader-go::packages`](ikarita-reader-go/packages.md) · The packages of the catalog that the Go packages import, and the environment variables that they read (21a): the facts that the core joins with the catalog. · uses 3, used by 1
- [module `ikarita-reader-go::patterns`](ikarita-reader-go/patterns.md) · The entry-point patterns of the Go reader (03c, 05c): each pattern is one small unit with its own example (D79). · uses 5, used by 7
- [module `ikarita-reader-go::relations`](ikarita-reader-go/relations.md) · The relations of the Go reader (05b, "Relations"): the import table, one fact `go-import` for each pair and file with the lowest line, and the imports of an ambiguous path. · uses 2, used by 1

### Row 5

- [module `ikarita-reader-go::child`](ikarita-reader-go/child.md) · The parse of the Go reader in its parse child (05a, "The parse child"; 03e; D156, D163). · uses 5, used by 1
- [module `ikarita-reader-go::from_files`](ikarita-reader-go/from_files.md) · Makes the list of the Go packages from the files alone, so an app gets its map also when the computer has no go or an old one. · uses 5, used by 1
- [module `ikarita-reader-go::modules`](ikarita-reader-go/modules.md) · The Go modules and their packages (05a, "How the reader finds its files" and "The calls of go"): the calls for each Go module in byte order of its `go.mod`, the short path and the folder of each package, and its files that are in the list. · uses 5, used by 4

### Row 6

- [module `ikarita-reader-go::constraint`](ikarita-reader-go/constraint.md) · Says if Go builds a file for linux/amd64: from the end of its name, its line //go:build and its lines // +build, with the rules of the package go/build. · uses 0, used by 1
- [module `ikarita-reader-go::doc`](ikarita-reader-go/doc.md) · The doc comment of one Go file (05b, "Descriptions", steps 2 to 4): the comment groups before the package clause, the group just before it, and its text by the rules of Go. · uses 0, used by 1
- [module `ikarita-reader-go::golist`](ikarita-reader-go/golist.md) · The two calls of `go` for one Go module (05a, "The calls of go"), and the fields of their output that the reader uses. · uses 1, used by 2
- [module `ikarita-reader-go::gomod`](ikarita-reader-go/gomod.md) · Reads the module path, the Go version and the ignored folders of a go.mod when the go command cannot answer. · uses 0, used by 2
- [module `ikarita-reader-go::kinds`](ikarita-reader-go/kinds.md) · The kinds of the parts of the Go reader (02a, D204): the role and the word of each. · uses 1, used by 1
- [module `ikarita-reader-go::literal`](ikarita-reader-go/literal.md) · The value of a Go string literal (05a, "Rules for the whole reader"): an `interpreted_string_literal` or a `raw_string_literal`, decoded by the rules of Go. · uses 0, used by 4

### Row 7

- [module `ikarita-reader-go::paths`](ikarita-reader-go/paths.md) · The paths of the Go reader (05a, "How the reader finds its files"): the skipped paths, the candidates and the joins of folders. · uses 0, used by 4
- [module `ikarita-reader-go::stack`](ikarita-reader-go/stack.md) · The size of the stack on which the Go reader parses and reads the Go files and runs the patterns (05a). tree-sitter parses with a stack of its own, and the code of the reader walks a tree with a cursor, not by recursion; the large stack is a margin for the code of the libraries. · uses 0, used by 1
- [module `ikarita-reader-go::tags`](ikarita-reader-go/tags.md) · The tags of a Go package (05b, "Tags"): the one fixed list of module path families of important third-party Go modules, and their tags. · uses 0, used by 3
- [module `ikarita-reader-go::tokens`](ikarita-reader-go/tokens.md) · The count of the tokens of a Go file before its parse (05a, "Rules for the whole reader"): a linear scan that never counts fewer tokens than Go has, so that tree-sitter never gets a file of too many tokens. · uses 0, used by 3
