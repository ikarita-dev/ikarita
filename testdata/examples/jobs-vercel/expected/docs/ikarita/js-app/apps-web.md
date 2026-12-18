---
type: Part
title: "Next.js app apps/web"
description: "The website of the shop, with its cron routes."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/web`

# Next.js app `apps/web`

- Kind: Next.js app
- Output: website
- Code: [`apps/web/package.json`](../../../apps/web/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website of the shop, with its cron routes.

## Entry points and pages

- REST `GET /api/cron/daily` · [TypeScript file `apps/web/app/api/cron/daily/route.ts`](apps-web/app/api/cron/daily/route~2ets.md) · [`apps/web/app/api/cron/daily/route.ts:2`](../../../apps/web/app/api/cron/daily/route.ts#L2)
- REST `GET /api/cron/weekly` · [TypeScript file `apps/web/app/api/cron/weekly/route.ts`](apps-web/app/api/cron/weekly/route~2ets.md) · [`apps/web/app/api/cron/weekly/route.ts:2`](../../../apps/web/app/api/cron/weekly/route.ts#L2)

## Uses

None.

## Used by

- [Vercel cron job `/api/cron/daily@apps/web`](../job/vercel-cron-~2fapi~2fcron~2fdaily@apps-web.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:3`](../../../apps/web/vercel.json#L3)
- [Vercel cron job `/api/cron/weekly`](../job/vercel-cron-~2fapi~2fcron~2fweekly.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:5`](../../../apps/web/vercel.json#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::this
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::outside
  subgraph js_app__apps_web ["Next.js app apps/web · website"]
    js_app__apps_web__app["folder app"]
  end
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web__app
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/web/app`](apps-web/app.md) · No description in the code. · uses 0, used by 2
