---
type: Part
title: "module ikarita-reader-js::run"
description: "One run of the reader before its facts: the Apps, the parse of their code files, the imports between the files and the files that each App keeps."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::run`

# module `ikarita-reader-js::run`

- Kind: module
- Code: [`crates/reader-js/src/run.rs`](../../../../crates/reader-js/src/run.rs)

## What it does

> One run of the reader before its facts: the Apps, the parse of their
> code files, the imports between the files and the files that each App
> keeps. A package with nothing left is no App (19a), and the run is
> made again without it; each file is parsed one time.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:8`](../../../../crates/reader-js/src/run.rs#L8)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/run.rs:10`](../../../../crates/reader-js/src/run.rs#L10)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/run.rs:11`](../../../../crates/reader-js/src/run.rs#L11)
- [module `ikarita-reader-js::entry`](entry.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:12`](../../../../crates/reader-js/src/run.rs#L12)
- [module `ikarita-reader-js::keep`](keep.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/run.rs:13`](../../../../crates/reader-js/src/run.rs#L13)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:14`](../../../../crates/reader-js/src/run.rs#L14)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/run.rs:15`](../../../../crates/reader-js/src/run.rs#L15)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:16`](../../../../crates/reader-js/src/run.rs#L16)
- [module `ikarita-reader-js::tsconfig`](tsconfig.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:17`](../../../../crates/reader-js/src/run.rs#L17)

Indirect: 30 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::calls`](calls.md) · approximate · `use` line · [`crates/reader-js/src/calls.rs:16`](../../../../crates/reader-js/src/calls.rs#L16)
- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line · [`crates/reader-js/src/facts.rs:22`](../../../../crates/reader-js/src/facts.rs#L22)
- [module `ikarita-reader-js::loose`](loose.md) · approximate · `use` line · [`crates/reader-js/src/loose.rs:12`](../../../../crates/reader-js/src/loose.rs#L12)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line · [`crates/reader-js/src/packages.rs:19`](../../../../crates/reader-js/src/packages.rs#L19)
- [module `ikarita-reader-js::reaches`](reaches.md) · approximate · `use` line · [`crates/reader-js/src/reaches.rs:11`](../../../../crates/reader-js/src/reaches.rs#L11)
- [module `ikarita-reader-js::reads`](reads.md) · approximate · `use` line · [`crates/reader-js/src/reads.rs:14`](../../../../crates/reader-js/src/reads.rs#L14)
- [module `ikarita-reader-js::request`](request.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-js/src/request.rs:19`](../../../../crates/reader-js/src/request.rs#L19)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · `use` line · [`crates/reader-js/src/sign_in.rs:15`](../../../../crates/reader-js/src/sign_in.rs#L15)
- [module `ikarita-reader-js::stays_out`](stays_out.md) · approximate · `use` line · [`crates/reader-js/src/stays_out.rs:11`](../../../../crates/reader-js/src/stays_out.rs#L11)

Indirect: 16 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
