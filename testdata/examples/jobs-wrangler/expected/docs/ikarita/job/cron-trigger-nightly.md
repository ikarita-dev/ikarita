---
type: Part
title: "cron trigger nightly"
description: "Cron trigger."
x-ikarita-format: "1"
---

[Map](../README.md) › cron trigger `nightly`

# cron trigger `nightly`

- Kind: cron trigger
- Role: job
- Code: [`crates/nightly/wrangler.toml:6`](../../../crates/nightly/wrangler.toml#L6)

## What it does

- Schedule (UTC): `*/15 * * * *`
- Schedule (UTC): `0 3 * * *`
- Environment: `staging: none`
- Environment: `test`
- Worker: `nightly`
- Wrangler file: [`crates/nightly/wrangler.toml`](../../../crates/nightly/wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [crate `nightly`](../crate/nightly.md) · exact · runs `scheduled` · [`crates/nightly/wrangler.toml:6`](../../../crates/nightly/wrangler.toml#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__nightly("crate nightly · Worker")
  job__cron_trigger_nightly>"cron trigger nightly"]:::this
  job__cron_trigger_nightly --> crate__nightly
  classDef this stroke-width:3px
```
