---
type: Part
title: "module ikarita-reader-rust::uses"
description: "The relations of the code (04c, \"use lines and paths in Rust code\" and \"Binding names\"): the crate names of each target, the alias table of each module, the resolution of each path, the binding names, and one fact for each from, to, fact and file, with the lowest line."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::uses`

# module `ikarita-reader-rust::uses`

- Kind: module
- Code: [`crates/reader-rust/src/uses.rs`](../../../../crates/reader-rust/src/uses.rs)

## What it does

> The relations of the code (04c, "use lines and paths in Rust code" and
> "Binding names"): the crate names of each target, the alias table of
> each module, the resolution of each path, the binding names, and one
> fact for each from, to, fact and file, with the lowest line.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/uses.rs:9`](../../../../crates/reader-rust/src/uses.rs#L9)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/uses.rs:13`](../../../../crates/reader-rust/src/uses.rs#L13)
- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/uses.rs:14`](../../../../crates/reader-rust/src/uses.rs#L14)
- [module `ikarita-reader-rust::dependencies`](dependencies.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/uses/crate_names.rs:7`](../../../../crates/reader-rust/src/uses/crate_names.rs#L7)
- [module `ikarita-reader-rust::lookup`](lookup.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-rust/src/uses.rs:15`](../../../../crates/reader-rust/src/uses.rs#L15)
- [module `ikarita-reader-rust::module_ids`](module_ids.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/uses.rs:16`](../../../../crates/reader-rust/src/uses.rs#L16)
- [module `ikarita-reader-rust::packages`](packages.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/uses.rs:17`](../../../../crates/reader-rust/src/uses.rs#L17)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-rust/src/uses.rs:18`](../../../../crates/reader-rust/src/uses.rs#L18)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/uses/handlers.rs:14`](../../../../crates/reader-rust/src/uses/handlers.rs#L14)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line · [`crates/reader-rust/src/uses.rs:19`](../../../../crates/reader-rust/src/uses.rs#L19)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:75`](../../../../crates/reader-rust/src/entries.rs#L75)
- [module `ikarita-reader-rust::request`](request.md) · approximate · `use` line · [`crates/reader-rust/src/request.rs:29`](../../../../crates/reader-rust/src/request.rs#L29)

Indirect: 14 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 8 related parts outside and 15 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::uses::constants`](uses/constants.md) · The string constants of each module of each target (04c, "Binding names", D363): one pass before the relations, so that a binding call in one crate can name a constant of another crate. · uses 3, used by 0
- [module `ikarita-reader-rust::uses::handlers`](uses/handlers.md) · The owner of a route by its handler (04d, D365): the handler path resolves by the rules of 04c in the module of the call. · uses 7, used by 0

### Row 2

- [module `ikarita-reader-rust::uses::crate_names`](uses/crate_names.md) · The crate names of each target (04c, "The names of the crates in the code"), and the module trees of all crates, for the lookup. · uses 5, used by 1
