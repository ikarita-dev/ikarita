---
type: Part
title: "cron trigger ikarita-share"
description: "Cron trigger."
x-ikarita-format: "1"
---

[Map](../README.md) › cron trigger `ikarita-share`

# cron trigger `ikarita-share`

- Kind: cron trigger
- Role: job
- Code: [`share-service/wrangler.toml:45`](../../../share-service/wrangler.toml#L45)

## What it does

- Schedule (UTC): `17 3 * * *`
- Environment: `test`
- Worker: `ikarita-share`
- Wrangler file: [`share-service/wrangler.toml`](../../../share-service/wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [crate `ikarita-share-service`](../crate/ikarita-share-service.md) · exact · runs `scheduled` · [`share-service/wrangler.toml:45`](../../../share-service/wrangler.toml#L45)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service("crate ikarita-share-service · Worker")
  job__cron_trigger_ikarita_share>"cron trigger ikarita-share"]:::this
  job__cron_trigger_ikarita_share --> crate__ikarita_share_service
  classDef this stroke-width:3px
```
