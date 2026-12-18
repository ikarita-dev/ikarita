---
type: Part
title: "TypeScript file apps/web/app/api/cron/weekly/route.ts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Next.js app `apps/web`](../../../../../apps-web.md) › [folder `apps/web/app`](../../../../app.md) › [folder `apps/web/app/api`](../../../api.md) › [folder `apps/web/app/api/cron`](../../cron.md) › [folder `apps/web/app/api/cron/weekly`](../weekly.md) › TypeScript file `apps/web/app/api/cron/weekly/route.ts`

# TypeScript file `apps/web/app/api/cron/weekly/route.ts`

- Kind: TypeScript file
- Code: [`apps/web/app/api/cron/weekly/route.ts`](../../../../../../../../apps/web/app/api/cron/weekly/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/cron/weekly` · [`apps/web/app/api/cron/weekly/route.ts:2`](../../../../../../../../apps/web/app/api/cron/weekly/route.ts#L2)

## Uses

None.

## Used by

- [Vercel cron job `/api/cron/weekly`](../../../../../../job/vercel-cron-~2fapi~2fcron~2fweekly.md) · exact · runs `/api/cron/weekly` · [`apps/web/vercel.json:5`](../../../../../../../../apps/web/vercel.json#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web__app__api__cron__weekly__route_T2ets["TypeScript file route.ts"]:::this
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]:::outside
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web__app__api__cron__weekly__route_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
