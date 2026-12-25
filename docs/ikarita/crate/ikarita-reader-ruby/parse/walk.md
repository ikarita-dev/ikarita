---
type: Part
title: "module ikarita-reader-ruby::parse::walk"
description: "The walk of the tree of a code file (27c, \"The references\", \"The resolution\"; 27b, \"Descriptions\"): each `class` and `module` with its full name, each constant reference with the nesting around it, each `require` line, and the comments that fill a whole line."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::walk`

# module `ikarita-reader-ruby::parse::walk`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/walk.rs`](../../../../../crates/reader-ruby/src/parse/walk.rs)

## What it does

> The walk of the tree of a code file (27c, "The references", "The
> resolution"; 27b, "Descriptions"): each `class` and `module` with its
> full name, each constant reference with the nesting around it, each
> `require` line, and the comments that fill a whole line. In a tree
> with an error, only the nodes before the first error count (D229).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::autoload`](autoload.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:323`](../../../../../crates/reader-ruby/src/parse/walk.rs#L323)
- [module `ikarita-reader-ruby::parse::constant`](constant.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/walk.rs:11`](../../../../../crates/reader-ruby/src/parse/walk.rs#L11)
- [module `ikarita-reader-ruby::parse::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parse/walk.rs:12`](../../../../../crates/reader-ruby/src/parse/walk.rs#L12)
- [module `ikarita-reader-ruby::parse::env`](env.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:98`](../../../../../crates/reader-ruby/src/parse/walk.rs#L98)
- [module `ikarita-reader-ruby::parse::model`](model.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:130`](../../../../../crates/reader-ruby/src/parse/walk.rs#L130)
- [module `ikarita-reader-ruby::parse::settings`](settings.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:122`](../../../../../crates/reader-ruby/src/parse/walk.rs#L122)
- [module `ikarita-reader-ruby::parse::shown`](shown.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:248`](../../../../../crates/reader-ruby/src/parse/walk.rs#L248)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
