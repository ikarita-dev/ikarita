---
type: Part
title: "module ikarita-core::hosted"
description: "The join of the Apps that only build the code of an App of another reader (27a, \"One box for a Rails app\"; D423): the JavaScript of a Rails app sits inside the Rails app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::hosted`

# module `ikarita-core::hosted`

- Kind: module
- Code: [`crates/core/src/hosted.rs`](../../../../crates/core/src/hosted.rs)

## What it does

> The join of the Apps that only build the code of an App of another
> reader (27a, "One box for a Rails app"; D423): the JavaScript of a
> Rails app sits inside the Rails app. Each App of `joins` goes into the
> App of `hosts` of a different reader with the deepest folder at or
> above its folder. Its box goes away: a folder of it with the folder of
> a part of the host becomes that part, and each other part moves under
> the part that took its parent. Its files, tags, entry points, pages
> and facts go to the host, and each fact that names a removed part names
> the part that took it. A folder that stays takes the word that the
> host gives that folder (D431). An App with no host stays as it is.
> An App of `inside` becomes a part of the host with its folder (D440).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/hosted.rs:15`](../../../../crates/core/src/hosted.rs#L15)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/hosted.rs:17`](../../../../crates/core/src/hosted.rs#L17)

Indirect: 27 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:18`](../../../../crates/core/src/build.rs#L18)
- [module `ikarita-core::folder_parts`](folder_parts.md) · approximate · 1 relation of a part inside · [`crates/core/src/folder_parts/served.rs:14`](../../../../crates/core/src/folder_parts/served.rs#L14)

Indirect: 21 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__folder_Uparts["module folder_parts"]
  crate__ikarita_core__hosted["module hosted"]:::this
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__build -.-> crate__ikarita_core__hosted
  crate__ikarita_core__folder_Uparts -.-> crate__ikarita_core__hosted
  crate__ikarita_core__hosted -.-> crate__ikarita_model
  crate__ikarita_core__hosted -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
