---
type: Part
title: "folder apps/web/app/api/cron"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `apps/web`](../../../apps-web.md) › [folder `apps/web/app`](../../app.md) › [folder `apps/web/app/api`](../api.md) › folder `apps/web/app/api/cron`

# folder `apps/web/app/api/cron`

- Kind: folder
- Code: [`apps/web/app/api/cron/daily/route.ts`](../../../../../../apps/web/app/api/cron/daily/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/cron/daily` · [TypeScript file `apps/web/app/api/cron/daily/route.ts`](cron/daily/route~2ets.md) · [`apps/web/app/api/cron/daily/route.ts:2`](../../../../../../apps/web/app/api/cron/daily/route.ts#L2)
- REST `GET /api/cron/weekly` · [TypeScript file `apps/web/app/api/cron/weekly/route.ts`](cron/weekly/route~2ets.md) · [`apps/web/app/api/cron/weekly/route.ts:2`](../../../../../../apps/web/app/api/cron/weekly/route.ts#L2)

## Uses

None.

## Used by

- [Vercel cron job `/api/cron/daily@apps/web`](../../../../job/vercel-cron-~2fapi~2fcron~2fdaily@apps-web.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:3`](../../../../../../apps/web/vercel.json#L3)
- [Vercel cron job `/api/cron/weekly`](../../../../job/vercel-cron-~2fapi~2fcron~2fweekly.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:5`](../../../../../../apps/web/vercel.json#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web__app__api__cron["folder cron"]:::this
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web__app__api__cron
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web__app__api__cron
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::outside
  subgraph js_app__apps_web__app__api__cron ["folder cron"]
    js_app__apps_web__app__api__cron__daily["folder daily"]
    js_app__apps_web__app__api__cron__weekly["folder weekly"]
  end
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web__app__api__cron__daily
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web__app__api__cron__weekly
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/web/app/api/cron/daily`](cron/daily.md) · No description in the code. · uses 0, used by 1
- [folder `apps/web/app/api/cron/weekly`](cron/weekly.md) · No description in the code. · uses 0, used by 1
