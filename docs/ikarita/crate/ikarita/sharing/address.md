---
type: Part
title: "module ikarita::sharing::address"
description: "The address of a share service (14a, \"The address of the service\"): the default, the option and the variable, the check and the normalised form; and the argument of `unshare`: a shared link or an identifier (14c, \"unshare\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::sharing`](../sharing.md) › module `ikarita::sharing::address`

# module `ikarita::sharing::address`

- Kind: module
- Code: [`src/sharing/address.rs`](../../../../../src/sharing/address.rs)

## What it does

> The address of a share service (14a, "The address of the service"):
> the default, the option and the variable, the check and the normalised
> form; and the argument of `unshare`: a shared link or an identifier
> (14c, "unshare").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/sharing/address.rs:9`](../../../../../src/sharing/address.rs#L9)
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/sharing/address.rs:10`](../../../../../src/sharing/address.rs#L10)

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 4 relations of parts inside · [`src/commands/open.rs:22`](../../../../../src/commands/open.rs#L22)
- [module `ikarita::sharing::answer`](answer.md) · approximate · `use` line · [`src/sharing/answer.rs:6`](../../../../../src/sharing/answer.rs#L6)
- [module `ikarita::sharing::client`](client.md) · approximate · `use` line · [`src/sharing/client.rs:17`](../../../../../src/sharing/client.rs#L17)
- [module `ikarita::sharing::record`](record.md) · approximate · `use` line, path in the code · [`src/sharing/record.rs:17`](../../../../../src/sharing/record.rs#L17)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__sharing__address["module address"]:::this
  crate__ikarita__sharing__answer["module answer"]
  crate__ikarita__sharing__client["module client"]
  crate__ikarita__sharing__record["module record"]
  crate__ikarita__commands -.-> crate__ikarita__sharing__address
  crate__ikarita__sharing__address -.-> crate__ikarita_model
  crate__ikarita__sharing__address -.-> crate__ikarita_share
  crate__ikarita__sharing__answer -.-> crate__ikarita__sharing__address
  crate__ikarita__sharing__client -.-> crate__ikarita__sharing__address
  crate__ikarita__sharing__record -.-> crate__ikarita__sharing__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
