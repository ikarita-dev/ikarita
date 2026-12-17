---
type: Part
title: "crate nightly"
description: "The Worker that cleans the old orders each night."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `nightly`

# crate `nightly`

- Kind: crate
- Output: Worker
- Code: [`crates/nightly/src/lib.rs`](../../../crates/nightly/src/lib.rs)
- Tags: `worker`

## What it does

The `description` in `Cargo.toml`: The Worker that cleans the old orders each night.

The doc comment:

> The Worker that cleans the old orders each night.

## Entry points and pages

- Worker `fetch` · [`crates/nightly/src/lib.rs:6`](../../../crates/nightly/src/lib.rs#L6)
- Worker `scheduled` · [`crates/nightly/src/lib.rs:12`](../../../crates/nightly/src/lib.rs#L12)

## Uses

None.

## Used by

- [cron trigger `nightly`](../job/cron-trigger-nightly.md) · exact · runs `scheduled` · [`crates/nightly/wrangler.toml:6`](../../../crates/nightly/wrangler.toml#L6)

## Neighbours

```mermaid
flowchart TB
  crate__nightly("crate nightly · Worker"):::this
  job__cron_trigger_nightly>"cron trigger nightly"]
  job__cron_trigger_nightly --> crate__nightly
  classDef this stroke-width:3px
```
