---
type: Part
title: "Vercel cron job /api/cron/weekly"
description: "Vercel cron job."
x-ikarita-format: "1"
---

[Map](../README.md) › Vercel cron job `/api/cron/weekly`

# Vercel cron job `/api/cron/weekly`

- Kind: Vercel cron job
- Role: job
- Code: [`apps/web/vercel.json:5`](../../../apps/web/vercel.json#L5)

## What it does

- Schedule (UTC): `0 6 * * 1`
- Route: `/api/cron/weekly`
- vercel.json: [`apps/web/vercel.json`](../../../apps/web/vercel.json)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Next.js app `apps/web`](../js-app/apps-web.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:5`](../../../apps/web/vercel.json#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website")
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::this
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web
  classDef this stroke-width:3px
```
