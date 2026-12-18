---
type: Part
title: "cron trigger not-read"
description: "Cron trigger."
x-ikarita-format: "1"
---

[Map](../README.md) › cron trigger `not-read`

# cron trigger `not-read`

- Kind: cron trigger
- Role: job
- Code: [`wrangler.toml:5`](../../../wrangler.toml#L5)

## What it does

- Schedule (UTC): `0 3 * * *`
- Environment: `staging: 0 3 * * *`
- Worker: `not-read`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

None.

## Used by

None.

## Neighbours

None.
