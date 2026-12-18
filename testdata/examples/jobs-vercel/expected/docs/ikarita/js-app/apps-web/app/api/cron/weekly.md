---
type: Part
title: "folder apps/web/app/api/cron/weekly"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `apps/web`](../../../../apps-web.md) › [folder `apps/web/app`](../../../app.md) › [folder `apps/web/app/api`](../../api.md) › [folder `apps/web/app/api/cron`](../cron.md) › folder `apps/web/app/api/cron/weekly`

# folder `apps/web/app/api/cron/weekly`

- Kind: folder
- Code: [`apps/web/app/api/cron/weekly/route.ts`](../../../../../../../apps/web/app/api/cron/weekly/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/cron/weekly` · [TypeScript file `apps/web/app/api/cron/weekly/route.ts`](weekly/route~2ets.md) · [`apps/web/app/api/cron/weekly/route.ts:2`](../../../../../../../apps/web/app/api/cron/weekly/route.ts#L2)

## Uses

None.

## Used by

- [Vercel cron job `/api/cron/weekly`](../../../../../job/vercel-cron-~2fapi~2fcron~2fweekly.md) · exact · 1 relation of a part inside · [`apps/web/vercel.json:5`](../../../../../../../apps/web/vercel.json#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web__app__api__cron__weekly["folder weekly"]:::this
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web__app__api__cron__weekly
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::outside
  subgraph js_app__apps_web__app__api__cron__weekly ["folder weekly"]
    js_app__apps_web__app__api__cron__weekly__route_T2ets["TypeScript file route.ts"]
  end
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web__app__api__cron__weekly__route_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/web/app/api/cron/weekly/route.ts`](weekly/route~2ets.md) · No description in the code. · uses 0, used by 1
