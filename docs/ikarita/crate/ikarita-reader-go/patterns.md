---
type: Part
title: "module ikarita-reader-go::patterns"
description: "The entry-point patterns of the Go reader (03c, 05c): each pattern is one small unit with its own example (D79)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::patterns`

# module `ikarita-reader-go::patterns`

- Kind: module
- Code: [`crates/reader-go/src/patterns.rs`](../../../../crates/reader-go/src/patterns.rs)

## What it does

> The entry-point patterns of the Go reader (03c, 05c): each pattern is
> one small unit with its own example (D79). The unit is one Go package:
> its built files that parse and have the name of the package. The owner
> of each entry point is the Go package.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/patterns.rs:21`](../../../../crates/reader-go/src/patterns.rs#L21)
- [module `ikarita-reader-go::literal`](literal.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/node.rs:8`](../../../../crates/reader-go/src/patterns/node.rs#L8)
- [module `ikarita-reader-go::package`](package.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/source.rs:110`](../../../../crates/reader-go/src/patterns/source.rs#L110)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-go/src/patterns.rs:23`](../../../../crates/reader-go/src/patterns.rs#L23)
- [module `ikarita-reader-go::tags`](tags.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/chi.rs:14`](../../../../crates/reader-go/src/patterns/chi.rs#L14)
- [module `ikarita-reader-go::tokens`](tokens.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/source.rs:15`](../../../../crates/reader-go/src/patterns/source.rs#L15)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:20`](../../../../crates/reader-go/src/child.rs#L20)
- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/entries.rs:13`](../../../../crates/reader-go/src/entries.rs#L13)
- [module `ikarita-reader-go::env`](env.md) · approximate · path in the code · [`crates/reader-go/src/env.rs:19`](../../../../crates/reader-go/src/env.rs#L19)
- [module `ikarita-reader-go::folders`](folders.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/folders.rs:13`](../../../../crates/reader-go/src/folders.rs#L13)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/package.rs:13`](../../../../crates/reader-go/src/package.rs#L13)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · path in the code · [`crates/reader-go/src/parse.rs:93`](../../../../crates/reader-go/src/parse.rs#L93)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 7 related parts outside and 22 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::patterns::chi`](patterns/chi.md) · The pattern `chi-route` (05c, "chi routes"): the route methods of a chi router that the receiver rule knows, with the prefixes of the `Route` and `Mount` calls around them in the syntax tree. · uses 5, used by 1
- [module `ikarita-reader-go::patterns::cobra`](patterns/cobra.md) · The pattern `cobra-command` (05c, "cobra commands", steps 5 to 7): the roots of the tree of commands, and a walk from each root, with a stack of its own. · uses 3, used by 1
- [module `ikarita-reader-go::patterns::net_http`](patterns/net_http.md) · The pattern `net-http-route` (05c, "net/http routes"): the calls `http.HandleFunc`, `http.Handle`, and `<mux>.HandleFunc`, `<mux>.Handle` on a mux that the receiver rule knows. · uses 4, used by 1
- [module `ikarita-reader-go::patterns::source`](patterns/source.md) · The files of the unit of a Go pattern (05a, "The memory of the reader"): each file gives its syntax tree one at a time, the tree that the reader kept, or else a tree parsed again from the file and dropped after its visit. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-go::patterns::node`](patterns/node.md) · What the Go patterns read in a syntax tree of tree-sitter (05c): the text and the line of a node, a string literal, the local name of an import, `<pkg>.X` and `<pkg>.T`, and a walk of the tree with a stack of its own, so that deep code cannot overflow the stack. · uses 2, used by 4
- [module `ikarita-reader-go::patterns::receiver`](patterns/receiver.md) · The receiver rule (05c, "The receiver rule"): the names of a Go package that hold a mux or a router, known by the text only, from a set of types and a set of constructors. · uses 2, used by 2
