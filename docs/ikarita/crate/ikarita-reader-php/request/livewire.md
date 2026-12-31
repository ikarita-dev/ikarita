---
type: Part
title: "module ikarita-reader-php::request::livewire"
description: "The components of Livewire in a Laravel app (33b): the class or the Blade file of a name in a template or in a route, and what a component runs when its page shows."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::livewire`

# module `ikarita-reader-php::request::livewire`

- Kind: module
- Code: [`crates/reader-php/src/request/livewire.rs`](../../../../../crates/reader-php/src/request/livewire.rs)

## What it does

> The components of Livewire in a Laravel app (33b): the class or the Blade file of a name in a template or in a route, and what a component runs when its page shows.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:5`](../../../../../crates/reader-php/src/request/livewire.rs#L5)
- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/livewire.rs:9`](../../../../../crates/reader-php/src/request/livewire.rs#L9)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:10`](../../../../../crates/reader-php/src/request/livewire.rs#L10)
- [module `ikarita-reader-php::classes`](../classes.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire.rs:11`](../../../../../crates/reader-php/src/request/livewire.rs#L11)
- [module `ikarita-reader-php::engine`](../engine.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire.rs:12`](../../../../../crates/reader-php/src/request/livewire.rs#L12)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:13`](../../../../../crates/reader-php/src/request/livewire.rs#L13)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:14`](../../../../../crates/reader-php/src/request/livewire.rs#L14)
- [module `ikarita-reader-php::request::layouts`](layouts.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire.rs:7`](../../../../../crates/reader-php/src/request/livewire.rs#L7)
- [module `ikarita-reader-php::request::steps`](steps.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire.rs:8`](../../../../../crates/reader-php/src/request/livewire.rs#L8)
- [module `ikarita-reader-php::routes`](../routes.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/livewire.rs:15`](../../../../../crates/reader-php/src/request/livewire.rs#L15)
- [module `ikarita-reader-php::run`](../run.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:16`](../../../../../crates/reader-php/src/request/livewire.rs#L16)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::request::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/lines.rs:10`](../../../../../crates/reader-php/src/request/lines.rs#L10)
- [module `ikarita-reader-php::request::not_followed`](not_followed.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/not_followed.rs:5`](../../../../../crates/reader-php/src/request/not_followed.rs#L5)
- [module `ikarita-reader-php::request::stations`](stations.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/stations.rs:5`](../../../../../crates/reader-php/src/request/stations.rs#L5)
- [module `ikarita-reader-php::request::templates`](templates.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/templates.rs:1`](../../../../../crates/reader-php/src/request/templates.rs#L1)

Indirect: 5 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__run["module run"]:::outside
  subgraph crate__ikarita_reader_php__request__livewire ["module livewire"]
    crate__ikarita_reader_php__request__livewire__names["module names"]
  end
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__run
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::request::livewire::names`](livewire/names.md) · The names of the components of Livewire: the ones that the code registers, and the class and the view of a name (33b). · uses 5, used by 0
