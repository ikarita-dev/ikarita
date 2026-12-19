---
type: Part
title: "module ikarita-reader-ruby::child"
description: "The parse of the reader in its parse child (27a, \"The limits\"; 03e; D163)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::child`

# module `ikarita-reader-ruby::child`

- Kind: module
- Code: [`crates/reader-ruby/src/child.rs`](../../../../crates/reader-ruby/src/child.rs)

## What it does

> The parse of the reader in its parse child (27a, "The limits"; 03e;
> D163). One request is one file: a code file, a `Gemfile` or a
> `.gemspec`. The reply says that a limit refuses the file, that it is
> minified, or gives its facts. The reader sends the requests to the
> parse child of the runner, or with no child serves them itself, with
> the same code. A child that stops on a file loses only that file: it
> is refused.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:13`](../../../../crates/reader-ruby/src/child.rs#L13)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:16`](../../../../crates/reader-ruby/src/child.rs#L16)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · path in the code · [`crates/reader-ruby/src/child.rs:217`](../../../../crates/reader-ruby/src/child.rs#L217)
- [module `ikarita-reader-ruby::stack`](stack.md) · approximate · `use` line · [`crates/reader-ruby/src/child.rs:17`](../../../../crates/reader-ruby/src/child.rs#L17)
- [module `ikarita-reader-ruby::tokens`](tokens.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:18`](../../../../crates/reader-ruby/src/child.rs#L18)
- [module `ikarita-reader-ruby::yaml`](yaml.md) · approximate · path in the code · [`crates/reader-ruby/src/child.rs:67`](../../../../crates/reader-ruby/src/child.rs#L67)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/apps.rs:10`](../../../../crates/reader-ruby/src/apps.rs#L10)
- [module `ikarita-reader-ruby::describe`](describe.md) · approximate · `use` line · [`crates/reader-ruby/src/describe.rs:10`](../../../../crates/reader-ruby/src/describe.rs#L10)
- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entries.rs:8`](../../../../crates/reader-ruby/src/entries.rs#L8)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entry_points.rs:13`](../../../../crates/reader-ruby/src/entry_points.rs#L13)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:12`](../../../../crates/reader-ruby/src/facts.rs#L12)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/jobs.rs:14`](../../../../crates/reader-ruby/src/jobs.rs#L14)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parts.rs:12`](../../../../crates/reader-ruby/src/parts.rs#L12)
- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:12`](../../../../crates/reader-ruby/src/run.rs#L12)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/services.rs:13`](../../../../crates/reader-ruby/src/services.rs#L13)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/word.rs:9`](../../../../crates/reader-ruby/src/word.rs#L9)

Indirect: 6 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
