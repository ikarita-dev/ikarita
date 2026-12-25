---
type: Part
title: "module ikarita-reader-ruby::mail"
description: "Finds the classes of a Rails app that send e-mails, and the mail service that the settings of production name."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::mail`

# module `ikarita-reader-ruby::mail`

- Kind: module
- Code: [`crates/reader-ruby/src/mail.rs`](../../../../crates/reader-ruby/src/mail.rs)

## What it does

The description file:

> Finds the classes of a Rails app that send e-mails, and the mail service that the settings of production name. A class that only reads a setting of the e-mails does not count.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 820e8f6. The code changed after this text.

The doc comment:

> The e-mails of a Rails app (33f, D885): which class sends them, and which
> service the settings of production name.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/mail.rs:4`](../../../../crates/reader-ruby/src/mail.rs#L4)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/mail.rs:6`](../../../../crates/reader-ruby/src/mail.rs#L6)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/mail.rs:7`](../../../../crates/reader-ruby/src/mail.rs#L7)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/mail.rs:8`](../../../../crates/reader-ruby/src/mail.rs#L8)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line · [`crates/reader-ruby/src/services.rs:16`](../../../../crates/reader-ruby/src/services.rs#L16)

Indirect: 19 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__mail["module mail"]:::this
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__services["module services"]
  crate__ikarita_reader_ruby__mail -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__mail -.-> crate__ikarita_reader_ruby__child
  crate__ikarita_reader_ruby__mail -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__mail -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__services -.-> crate__ikarita_reader_ruby__mail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
