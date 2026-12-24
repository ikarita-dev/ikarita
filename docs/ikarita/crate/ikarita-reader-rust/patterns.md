---
type: Part
title: "module ikarita-reader-rust::patterns"
description: "The entry-point patterns of the Rust reader (03c, 04d): each pattern is one small unit with its own example (D79)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::patterns`

# module `ikarita-reader-rust::patterns`

- Kind: module
- Code: [`crates/reader-rust/src/patterns.rs`](../../../../crates/reader-rust/src/patterns.rs)

## What it does

> The entry-point patterns of the Rust reader (03c, 04d): each pattern
> is one small unit with its own example (D79). The reader runs a
> pattern on each crate with a normal dependency on its library, adds
> the pattern identifier, and gives each item to its owner: the deepest
> part that contains its place.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 11 relations of parts inside · [`crates/reader-rust/src/patterns.rs:23`](../../../../crates/reader-rust/src/patterns.rs#L23)
- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/patterns/strip.rs:9`](../../../../crates/reader-rust/src/patterns/strip.rs#L9)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-rust/src/patterns.rs:25`](../../../../crates/reader-rust/src/patterns.rs#L25)
- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line · [`crates/reader-rust/src/patterns.rs:26`](../../../../crates/reader-rust/src/patterns.rs#L26)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/patterns.rs:27`](../../../../crates/reader-rust/src/patterns.rs#L27)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-rust/src/patterns.rs:28`](../../../../crates/reader-rust/src/patterns.rs#L28)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::child`](child.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:13`](../../../../crates/reader-rust/src/child.rs#L13)
- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code, and 3 relations of parts inside · [`crates/reader-rust/src/entries.rs:78`](../../../../crates/reader-rust/src/entries.rs#L78)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source.rs:15`](../../../../crates/reader-rust/src/source.rs#L15)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/uses/handlers.rs:14`](../../../../crates/reader-rust/src/uses/handlers.rs#L14)

Indirect: 11 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 13 parts inside, 5 related parts outside and 31 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::patterns::askama`](patterns/askama.md) · The pattern `askama-template` (04d, "Askama templates as pages"): a struct or an enum with `Template` in its derive list and an attribute `#[template(...)]` with `path = "<literal>"`. · uses 2, used by 0
- [module `ikarita-reader-rust::patterns::axum`](patterns/axum.md) · The pattern `axum-route` (04d, "Axum routes"): each method call `.route(<path>, <method router>)`, with the prefixes of the `.nest` calls around it in the same expression. · uses 2, used by 1
- [module `ikarita-reader-rust::patterns::handler`](patterns/handler.md) · The routes whose handler is a path (04d, D365): the relations step resolves the path, and the route moves from its owner by place to the module of the handler. · uses 2, used by 0
- [module `ikarita-reader-rust::patterns::owner`](patterns/owner.md) · The owner of an entry point or a page (02b, 04d): the deepest part that contains the code at its place. · uses 1, used by 0
- [module `ikarita-reader-rust::patterns::rmcp`](patterns/rmcp.md) · The pattern `rmcp-tool` (04d, "rmcp tools"): a function, free or in an `impl` block, with the attribute `#[tool]` or `#[rmcp::tool]`, with or with no arguments. · uses 3, used by 0
- [module `ikarita-reader-rust::patterns::strip`](patterns/strip.md) · The syntax tree that the patterns read (04d, "A pattern does not look inside test items"): the tree of the file with each test item removed, at each level: the items of the file, of a module written inside it, of an `impl` block, of a trait, and of a block. · uses 1, used by 0

### Row 2

- [module `ikarita-reader-rust::patterns::tauri`](patterns/tauri.md) · The pattern `tauri-command` (04d, "Tauri commands"): a function with `#[tauri::command]`, or with `#[command]` when the same file has a `use` item that imports `tauri::command`. · uses 4, used by 0
- [module `ikarita-reader-rust::patterns::unit`](patterns/unit.md) · The unit of a Rust pattern (03c, 04d): one crate. · uses 0, used by 0
- [module `ikarita-reader-rust::patterns::worker`](patterns/worker.md) · The pattern `worker-event` (04d, "Worker handlers"): a function with the attribute `#[event(...)]` or `#[worker::event(...)]` whose arguments hold `fetch`, `scheduled` or `queue`. · uses 2, used by 0
- [module `ikarita-reader-rust::patterns::worker_router`](patterns/worker_router.md) · The pattern `worker-router` (04d, "worker::Router routes", D364): a chain of method calls whose first receiver is `Router::new()` or `Router::with_data(<data>)`. · uses 4, used by 1

### Row 3

- [module `ikarita-reader-rust::patterns::summary`](patterns/summary.md) · What a pattern takes from one file (04b, "The memory of the reader"; 04d): a small summary that the reader takes while it holds the syntax tree of the file for the walk. · uses 3, used by 1

### Row 4

- [module `ikarita-reader-rust::patterns::clap`](patterns/clap.md) · The pattern `clap-command` (04d, "clap derive commands"): the commands of the derive style of clap, from each root down its subcommand enums. · uses 3, used by 2
- [module `ikarita-reader-rust::patterns::syntax`](patterns/syntax.md) · What the Rust patterns read in attributes (04d): the path of an attribute, a word or a `key = "literal"` at the top level of its arguments, the names of a derive list, and the line of a token. · uses 1, used by 7
