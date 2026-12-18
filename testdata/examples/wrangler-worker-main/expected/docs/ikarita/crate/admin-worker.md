---
type: Part
title: "crate admin-worker"
description: "The Worker of the administrators, deployed from deploy/admin."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `admin-worker`

# crate `admin-worker`

- Kind: crate
- Output: Worker
- Code: [`crates/admin-worker/src/lib.rs`](../../../crates/admin-worker/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker of the administrators, deployed from deploy/admin.

## Entry points and pages

- Worker `fetch` · [`crates/admin-worker/src/lib.rs:6`](../../../crates/admin-worker/src/lib.rs#L6)

## Uses

- [D1 database `admin`](../data-store/d1-admin.md) · exact · binding `DB` · [`crates/admin-worker/src/lib.rs:8`](../../../crates/admin-worker/src/lib.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__admin_worker("crate admin-worker · Worker"):::this
  data_store__d1_admin[("D1 database admin")]
  crate__admin_worker --> data_store__d1_admin
  classDef this stroke-width:3px
```
