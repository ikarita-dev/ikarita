---
type: Part
title: "module ikarita-share::api"
description: "The API version 1 of the share service (14b): the routes, the headers, the forms of the values of the headers and of an identifier, and the limits."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share`](../ikarita-share.md) › module `ikarita-share::api`

# module `ikarita-share::api`

- Kind: module
- Code: [`crates/share/src/api.rs`](../../../../crates/share/src/api.rs)

## What it does

> The API version 1 of the share service (14b): the routes, the headers,
> the forms of the values of the headers and of an identifier, and the
> limits. The share service checks each request with these functions,
> and the tool (`share`, `unshare`, 14c) makes its requests with them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/share/src/api.rs:7`](../../../../crates/share/src/api.rs#L7)

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 7 relations of parts inside · [`src/cli/args.rs:13`](../../../../src/cli/args.rs#L13)
- [crate `ikarita-share-service`](../ikarita-share-service.md) · approximate · 6 relations of parts inside · [`share-service/src/answer.rs:5`](../../../../share-service/src/answer.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share_service("crate ikarita-share-service · Worker"):::outside
  crate__ikarita_share__api["module api"]:::this
  crate__ikarita -.-> crate__ikarita_share__api
  crate__ikarita_share_service -.-> crate__ikarita_share__api
  crate__ikarita_share__api -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
