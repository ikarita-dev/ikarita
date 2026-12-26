---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## The path of a request

In [Next.js app `apps/web`](js-app/apps-web.md):

- The way in: [folder `apps/web/app`](js-app/apps-web/app.md) · URLs: 2
- The code that answers: [folder `apps/web/app`](js-app/apps-web/app.md)
- The pages: [folder `apps/web/app`](js-app/apps-web/app.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function
- entry points of frameworks with no pattern
- jobs whose code is not on the map
  - [`tools/vercel.json:2`](../../tools/vercel.json#L2)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- vercel.json files that cannot be read
  - [`vercel.json`](../../vercel.json)

## Descriptions

6 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `apps/web/app/api/cron/daily/route.ts`](js-app/apps-web/app/api/cron/daily/route~2ets.md) · [`apps/web/app/api/cron/daily/route.ts`](../../apps/web/app/api/cron/daily/route.ts)
- [TypeScript file `apps/web/app/api/cron/weekly/route.ts`](js-app/apps-web/app/api/cron/weekly/route~2ets.md) · [`apps/web/app/api/cron/weekly/route.ts`](../../apps/web/app/api/cron/weekly/route.ts)
- [folder `apps/web/app/api`](js-app/apps-web/app/api.md) · [`apps/web/app/api/cron/daily/route.ts`](../../apps/web/app/api/cron/daily/route.ts)
- [folder `apps/web/app/api/cron`](js-app/apps-web/app/api/cron.md) · [`apps/web/app/api/cron/daily/route.ts`](../../apps/web/app/api/cron/daily/route.ts)
- [folder `apps/web/app/api/cron/daily`](js-app/apps-web/app/api/cron/daily.md) · [`apps/web/app/api/cron/daily/route.ts`](../../apps/web/app/api/cron/daily/route.ts)
- [folder `apps/web/app/api/cron/weekly`](js-app/apps-web/app/api/cron/weekly.md) · [`apps/web/app/api/cron/weekly/route.ts`](../../apps/web/app/api/cron/weekly/route.ts)

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website")
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web>"Vercel cron job /api/cron/daily@apps/web"]
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Atools>"Vercel cron job /api/cron/daily@tools"]
  job__vercel_cron__T2fapi_T2fcron_T2fweekly>"Vercel cron job /api/cron/weekly"]
  job__vercel_cron__T2fapi_T2fcron_T2fdaily_Aapps_web --> js_app__apps_web
  job__vercel_cron__T2fapi_T2fcron_T2fweekly --> js_app__apps_web
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [Vercel cron job `/api/cron/daily@apps/web`](job/vercel-cron-~2fapi~2fcron~2fdaily@apps-web.md) · Vercel cron job. · uses 1, used by 0
- [Vercel cron job `/api/cron/daily@tools`](job/vercel-cron-~2fapi~2fcron~2fdaily@tools.md) · Vercel cron job. · uses 0, used by 0
- [Vercel cron job `/api/cron/weekly`](job/vercel-cron-~2fapi~2fcron~2fweekly.md) · Vercel cron job. · uses 1, used by 0

### Row 2

- [Next.js app `apps/web`](js-app/apps-web.md) · website · The website of the shop, with its cron routes. · uses 0, used by 2
