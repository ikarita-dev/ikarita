---
type: Part
title: "Vercel cron job /api/orders"
description: "Vercel cron job."
x-ikarita-format: "1"
---

[Map](../README.md) › Vercel cron job `/api/orders`

# Vercel cron job `/api/orders`

- Kind: Vercel cron job
- Role: job
- Code: [`vercel.json:3`](../../../vercel.json#L3)

## What it does

- Schedule (UTC): `0 5 * * *`
- Route: `/api/orders`
- vercel.json: [`vercel.json`](../../../vercel.json)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Next.js app `shop`](../js-app/@root.md) · exact · 1 relation of a part inside · [`vercel.json:3`](../../../vercel.json#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Next.js app shop · website")
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::this
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot
  classDef this stroke-width:3px
```
