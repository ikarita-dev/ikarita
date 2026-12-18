---
type: Part
title: "module ikarita::sharing::client"
description: "The requests of `share` and `unshare` to the share service (14c, \"The request\"): `ureq` with rustls, its `ring` provider and the root certificates of the system (16d)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::sharing`](../sharing.md) › module `ikarita::sharing::client`

# module `ikarita::sharing::client`

- Kind: module
- Code: [`src/sharing/client.rs`](../../../../../src/sharing/client.rs)

## What it does

> The requests of `share` and `unshare` to the share service (14c, "The
> request"): `ureq` with rustls, its `ring` provider and the root
> certificates of the system (16d). Each request has only the headers
> that 14c names, follows no redirect, has 10 seconds to connect and 60
> seconds in all, and obeys the proxy variables of the environment.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/sharing/client.rs:12`](../../../../../src/sharing/client.rs#L12)
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/sharing/client.rs:13`](../../../../../src/sharing/client.rs#L13)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/sharing/client.rs:18`](../../../../../src/sharing/client.rs#L18)
- [module `ikarita::sharing::address`](address.md) · approximate · `use` line · [`src/sharing/client.rs:17`](../../../../../src/sharing/client.rs#L17)

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 3 relations of parts inside · [`src/commands/open/served.rs:18`](../../../../../src/commands/open/served.rs#L18)
- [module `ikarita::serve`](../serve.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:13`](../../../../../src/serve/routes.rs#L13)
- [module `ikarita::sharing::answer`](answer.md) · approximate · `use` line, path in the code · [`src/sharing/answer.rs:7`](../../../../../src/sharing/answer.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__serve["module serve"]:::outside
  crate__ikarita__sharing__address["module address"]
  crate__ikarita__sharing__answer["module answer"]
  crate__ikarita__sharing__client["module client"]:::this
  crate__ikarita__commands -.-> crate__ikarita__sharing__client
  crate__ikarita__serve -.-> crate__ikarita__sharing__client
  crate__ikarita__sharing__answer -.-> crate__ikarita__sharing__client
  crate__ikarita__sharing__client -.-> crate__ikarita_model
  crate__ikarita__sharing__client -.-> crate__ikarita_share
  crate__ikarita__sharing__client -.-> crate__ikarita__messages
  crate__ikarita__sharing__client -.-> crate__ikarita__sharing__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
