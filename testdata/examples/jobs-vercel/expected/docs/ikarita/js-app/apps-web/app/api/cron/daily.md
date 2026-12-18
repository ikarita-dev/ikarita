---
type: Part
title: "folder apps/web/app/api/cron/daily"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `apps/web`](../../../../apps-web.md) › [folder `apps/web/app`](../../../app.md) › [folder `apps/web/app/api`](../../api.md) › [folder `apps/web/app/api/cron`](../cron.md) › folder `apps/web/app/api/cron/daily`

# folder `apps/web/app/api/cron/daily`

- Kind: folder
- Code: [`apps/web/app/api/cron/daily/route.ts`](../../../../../../../apps/web/app/api/cron/daily/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/cron/daily` · [TypeScript file `apps/web/app/api/cron/daily/route.ts`](daily/route~2ets.md) · [`apps/web/app/api/cron/daily/route.ts:2`](../../../../../../../apps/web/app/api/cron/daily/route.ts#L2)

## Uses

None.

## Used by

- [Vercel cron job `/api/cron/daily@apps/web`](../../../../../job/vercel-cron-~2fapi~2fcron~2fdaily@apps-web.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:3`](../../../../../../../apps/web/vercel.json#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web__app__api__cron__daily["folder daily"]:::this
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web__app__api__cron__daily
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]:::outside
  subgraph js_app__apps_web__app__api__cron__daily ["folder daily"]
    js_app__apps_web__app__api__cron__daily__route_T2ets["TypeScript file route.ts"]
  end
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web__app__api__cron__daily__route_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/web/app/api/cron/daily/route.ts`](daily/route~2ets.md) · No description in the code. · uses 0, used by 1
