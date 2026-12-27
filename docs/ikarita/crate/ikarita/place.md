---
type: Part
title: "module ikarita::place"
description: "A file below a trusted folder, reached through the handle of each folder on its way (09a, 13a): no symbolic link is followed, so nothing is read, written or deleted outside of the trusted folder, also when a folder is replaced by a link during the run."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::place`

# module `ikarita::place`

- Kind: module
- Code: [`src/place.rs`](../../../../src/place.rs)

## What it does

> A file below a trusted folder, reached through the handle of each folder
> on its way (09a, 13a): no symbolic link is followed, so nothing is read,
> written or deleted outside of the trusted folder, also when a folder is
> replaced by a link during the run. The trusted folder is the root of the
> working folder or the git folder; it can be a link itself.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::description_file`](description_file.md) · approximate · `use` line, path in the code · [`src/description_file.rs:27`](../../../../src/description_file.rs#L27)
- [module `ikarita::guarded`](guarded.md) · approximate · `use` line, path in the code · [`src/guarded.rs:11`](../../../../src/guarded.rs#L11)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/kept.rs:14`](../../../../src/history/kept.rs#L14)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/setup/safe_write.rs:13`](../../../../src/setup/safe_write.rs#L13)
- [module `ikarita::write`](write.md) · approximate · `use` line, path in the code · [`src/write.rs:20`](../../../../src/write.rs#L20)

Indirect: 21 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__description_Ufile["module description_file"]
  crate__ikarita__guarded["module guarded"]
  crate__ikarita__history["module history"]
  crate__ikarita__place["module place"]:::this
  crate__ikarita__setup["module setup"]
  crate__ikarita__write["module write"]
  crate__ikarita__description_Ufile -.-> crate__ikarita__place
  crate__ikarita__guarded -.-> crate__ikarita__place
  crate__ikarita__history -.-> crate__ikarita__place
  crate__ikarita__setup -.-> crate__ikarita__place
  crate__ikarita__write -.-> crate__ikarita__place
  classDef this stroke-width:3px
```
