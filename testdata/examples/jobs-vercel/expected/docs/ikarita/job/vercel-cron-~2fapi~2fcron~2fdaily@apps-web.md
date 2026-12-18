---
type: Part
title: "Vercel cron job /api/cron/daily@apps/web"
description: "Vercel cron job."
x-ikarita-format: "1"
---

[Map](../README.md) › Vercel cron job `/api/cron/daily@apps/web`

# Vercel cron job `/api/cron/daily@apps/web`

- Kind: Vercel cron job
- Role: job
- Code: [`apps/web/vercel.json:3`](../../../apps/web/vercel.json#L3)

## What it does

- Schedule (UTC): `0 17 * * *`
- Schedule (UTC): `0 5 * * *`
- Route: `/api/cron/daily`
- vercel.json: [`apps/web/vercel.json`](../../../apps/web/vercel.json)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Next.js app `apps/web`](../js-app/apps-web.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:3`](../../../apps/web/vercel.json#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website")
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]:::this
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web
  classDef this stroke-width:3px
```
