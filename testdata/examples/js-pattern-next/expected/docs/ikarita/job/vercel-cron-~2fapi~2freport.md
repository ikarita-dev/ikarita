---
type: Part
title: "Vercel cron job /api/report"
description: "Vercel cron job."
x-ikarita-format: "1"
---

[Map](../README.md) › Vercel cron job `/api/report`

# Vercel cron job `/api/report`

- Kind: Vercel cron job
- Role: job
- Code: [`vercel.json:4`](../../../vercel.json#L4)

## What it does

- Schedule (UTC): `0 6 * * *`
- Route: `/api/report`
- vercel.json: [`vercel.json`](../../../vercel.json)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Next.js app `shop`](../js-app/@root.md) · exact · runs `/api/report` · [`vercel.json:4`](../../../vercel.json#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Next.js app shop · website")
  job__vercel_cron__T2fapi_T2freport>"Vercel cron job /api/report"]:::this
  job__vercel_cron__T2fapi_T2freport --> js_app___Aroot
  classDef this stroke-width:3px
```
