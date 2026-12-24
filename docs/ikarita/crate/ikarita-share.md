---
type: Part
title: "crate ikarita-share"
description: "The share format: the API version 1 and the layout of the locked bytes, with the lock as an option."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-share`

# crate `ikarita-share`

- Kind: crate
- Output: library
- Code: [`crates/share/src/lib.rs`](../../../crates/share/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The share format: the API version 1 and the layout of the locked bytes, with the lock as an option.

The doc comment:

> The share format: the API version 1 and the layout of the locked bytes, with the lock as an option.
>
> The layout `IKS1` of the locked bytes and its limits are always here
> (14d), because the share service checks the magic of each upload. The
> lock itself (the compression, AES-256-GCM and the key) is only in the
> feature `lock`, so that the service has no code that could read a
> snapshot (D83, 16a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/share/Cargo.toml:11`](../../../crates/share/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 11 relations of parts inside · [`Cargo.toml:92`](../../../Cargo.toml#L92)
- [crate `ikarita-share-service`](ikarita-share-service.md) · exact · Cargo dependency, and 7 relations of parts inside · [`share-service/Cargo.toml:14`](../../../share-service/Cargo.toml#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_share("crate ikarita-share · library"):::this
  crate__ikarita_share_service("crate ikarita-share-service · Worker")
  crate__ikarita --> crate__ikarita_share
  crate__ikarita_share --> crate__ikarita_model
  crate__ikarita_share_service --> crate__ikarita_share
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share_service("crate ikarita-share-service · Worker"):::outside
  subgraph crate__ikarita_share ["crate ikarita-share · library"]
    crate__ikarita_share__api["module api"]
    crate__ikarita_share__layout["module layout"]
    crate__ikarita_share__lock["module lock"]
  end
  crate__ikarita -.-> crate__ikarita_share__api
  crate__ikarita -.-> crate__ikarita_share__lock
  crate__ikarita_share_service -.-> crate__ikarita_share__api
  crate__ikarita_share__api -.-> crate__ikarita_model
  crate__ikarita_share__lock -.-> crate__ikarita_share__layout
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-share::api`](ikarita-share/api.md) · The API version 1 of the share service (14b): the routes, the headers, the forms of the values of the headers and of an identifier, and the limits. · uses 1, used by 2
- [module `ikarita-share::lock`](ikarita-share/lock.md) · The lock of a snapshot (14d): raw DEFLATE at the best level, then AES-256-GCM with a new key and a new nonce from the random source of the system, and the additional authenticated data `IKS1`. · uses 1, used by 1

### Row 2

- [module `ikarita-share::layout`](ikarita-share/layout.md) · The layout of the locked bytes, version 1 (14d, "The steps of the tool", step 5): · uses 0, used by 1
