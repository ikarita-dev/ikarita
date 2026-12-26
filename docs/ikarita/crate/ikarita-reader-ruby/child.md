---
type: Part
title: "module ikarita-reader-ruby::child"
description: "The parse of the reader in its parse child (27a, \"The limits\"; 03e; D163, D490)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::child`

# module `ikarita-reader-ruby::child`

- Kind: module
- Code: [`crates/reader-ruby/src/child.rs`](../../../../crates/reader-ruby/src/child.rs)

## What it does

> The parse of the reader in its parse child (27a, "The limits"; 03e;
> D163, D490). One request holds one or more files: code files, a
> `Gemfile`, a `.gemspec`. The reply gives, for each file, that a limit
> refuses it, that it is minified, or its facts. The reader sends the
> requests to the parse child of the runner, or with no child serves
> them itself, with the same code. When a child stops on a request, the
> reader sends each of its files alone: a file that stops a child alone
> is refused, and costs only itself.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/child.rs:76`](../../../../crates/reader-ruby/src/child.rs#L76)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-ruby/src/child.rs:13`](../../../../crates/reader-ruby/src/child.rs#L13)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:16`](../../../../crates/reader-ruby/src/child.rs#L16)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · path in the code · [`crates/reader-ruby/src/child.rs:146`](../../../../crates/reader-ruby/src/child.rs#L146)
- [module `ikarita-reader-ruby::stack`](stack.md) · approximate · `use` line · [`crates/reader-ruby/src/child.rs:17`](../../../../crates/reader-ruby/src/child.rs#L17)

Indirect: 17 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/apps.rs:10`](../../../../crates/reader-ruby/src/apps.rs#L10)
- [module `ikarita-reader-ruby::describe`](describe.md) · approximate · `use` line · [`crates/reader-ruby/src/describe.rs:10`](../../../../crates/reader-ruby/src/describe.rs#L10)
- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entries.rs:8`](../../../../crates/reader-ruby/src/entries.rs#L8)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entry_points.rs:14`](../../../../crates/reader-ruby/src/entry_points.rs#L14)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line · [`crates/reader-ruby/src/facts.rs:13`](../../../../crates/reader-ruby/src/facts.rs#L13)
- [module `ikarita-reader-ruby::inflections`](inflections.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflections.rs:10`](../../../../crates/reader-ruby/src/inflections.rs#L10)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/jobs.rs:15`](../../../../crates/reader-ruby/src/jobs.rs#L15)
- [module `ikarita-reader-ruby::mail`](mail.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/mail.rs:6`](../../../../crates/reader-ruby/src/mail.rs#L6)
- [module `ikarita-reader-ruby::named`](named.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/named.rs:6`](../../../../crates/reader-ruby/src/named.rs#L6)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parts.rs:12`](../../../../crates/reader-ruby/src/parts.rs#L12)
- [module `ikarita-reader-ruby::request`](request.md) · approximate · 5 relations of parts inside · [`crates/reader-ruby/src/request/lines.rs:15`](../../../../crates/reader-ruby/src/request/lines.rs#L15)
- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:12`](../../../../crates/reader-ruby/src/run.rs#L12)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/services.rs:13`](../../../../crates/reader-ruby/src/services.rs#L13)
- [module `ikarita-reader-ruby::tables`](tables.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/tables.rs:11`](../../../../crates/reader-ruby/src/tables.rs#L11)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/word.rs:9`](../../../../crates/reader-ruby/src/word.rs#L9)

Indirect: 5 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_ruby__child ["module child"]
    crate__ikarita_reader_ruby__child__files["module files"]
  end
  crate__ikarita_reader_ruby__child__files -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::child::files`](child/files.md) · The side of the reader: the files of one run, parsed once each, with many files in each request to the parse child (03e, 27a; D163, D490). · uses 1, used by 0
