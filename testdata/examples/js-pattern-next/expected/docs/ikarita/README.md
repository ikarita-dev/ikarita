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

In [Next.js app `shop`](js-app/@root.md):

- The way in: [folder `app`](js-app/@root/app.md) · URLs: 6
- The code that answers: [folder `app`](js-app/@root/app.md)
- The pages: [folder `app`](js-app/@root/app.md)

In [Next.js app `legacy`](js-app/legacy.md):

- The way in: [folder `legacy/pages`](js-app/legacy/pages.md) · URLs: 3
- The code that answers: [folder `legacy/pages`](js-app/legacy/pages.md)
- The pages: [folder `legacy/pages`](js-app/legacy/pages.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- route files whose methods the map cannot read
  - [`app/api/broken/route.ts`](../../app/api/broken/route.ts)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

33 of 35 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `app/(shop)/cart/page.tsx`](js-app/@root/app/~28shop~29/cart/page~2etsx.md) · [`app/(shop)/cart/page.tsx`](../../app/%28shop%29/cart/page.tsx)
- [TypeScript file `app/@modal/(.)photo/[id]/page.tsx`](js-app/@root/app/~40modal/~28~2e~29photo/~5bid~5d/page~2etsx.md) · [`app/@modal/(.)photo/[id]/page.tsx`](../../app/@modal/%28.%29photo/%5Bid%5D/page.tsx)
- [TypeScript file `app/_lib/page.tsx`](js-app/@root/app/_lib/page~2etsx.md) · [`app/_lib/page.tsx`](../../app/_lib/page.tsx)
- [TypeScript file `app/api/auth/[...all]/route.ts`](js-app/@root/app/api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts`](../../app/api/auth/%5B...all%5D/route.ts)
- [TypeScript file `app/api/broken/route.ts`](js-app/@root/app/api/broken/route~2ets.md) · [`app/api/broken/route.ts`](../../app/api/broken/route.ts)
- [TypeScript file `app/api/broken/x.ts`](js-app/@root/app/api/broken/x~2ets.md) · [`app/api/broken/x.ts`](../../app/api/broken/x.ts)
- [TypeScript file `app/api/orders/route.ts`](js-app/@root/app/api/orders/route~2ets.md) · [`app/api/orders/route.ts`](../../app/api/orders/route.ts)
- [TypeScript file `app/blog/[slug]/page.tsx`](js-app/@root/app/blog/~5bslug~5d/page~2etsx.md) · [`app/blog/[slug]/page.tsx`](../../app/blog/%5Bslug%5D/page.tsx)
- [TypeScript file `app/layout.tsx`](js-app/@root/app/layout~2etsx.md) · [`app/layout.tsx`](../../app/layout.tsx)
- [TypeScript file `app/page.tsx`](js-app/@root/app/page~2etsx.md) · [`app/page.tsx`](../../app/page.tsx)
- [TypeScript file `app/sitemap.ts`](js-app/@root/app/sitemap~2ets.md) · [`app/sitemap.ts`](../../app/sitemap.ts)
- [TypeScript file `components/Form.tsx`](js-app/@root/components/+f+orm~2etsx.md) · [`components/Form.tsx`](../../components/Form.tsx)
- [TypeScript file `components/auth.ts`](js-app/@root/components/auth~2ets.md) · [`components/auth.ts`](../../components/auth.ts)
- [TypeScript file `legacy/pages/_app.tsx`](js-app/legacy/pages/_app~2etsx.md) · [`legacy/pages/_app.tsx`](../../legacy/pages/_app.tsx)
- [TypeScript file `legacy/pages/api/hello.ts`](js-app/legacy/pages/api/hello~2ets.md) · [`legacy/pages/api/hello.ts`](../../legacy/pages/api/hello.ts)
- [TypeScript file `legacy/pages/blog/[id].tsx`](js-app/legacy/pages/blog/~5bid~5d~2etsx.md) · [`legacy/pages/blog/[id].tsx`](../../legacy/pages/blog/%5Bid%5D.tsx)
- [TypeScript file `legacy/pages/index.tsx`](js-app/legacy/pages/index~2etsx.md) · [`legacy/pages/index.tsx`](../../legacy/pages/index.tsx)
- [folder `app/(shop)`](js-app/@root/app/~28shop~29.md) · [`app/(shop)/cart/page.tsx`](../../app/%28shop%29/cart/page.tsx)
- [folder `app/(shop)/cart`](js-app/@root/app/~28shop~29/cart.md) · [`app/(shop)/cart/page.tsx`](../../app/%28shop%29/cart/page.tsx)
- [folder `app/@modal`](js-app/@root/app/~40modal.md) · [`app/@modal/(.)photo/[id]/page.tsx`](../../app/@modal/%28.%29photo/%5Bid%5D/page.tsx)
- [folder `app/@modal/(.)photo`](js-app/@root/app/~40modal/~28~2e~29photo.md) · [`app/@modal/(.)photo/[id]/page.tsx`](../../app/@modal/%28.%29photo/%5Bid%5D/page.tsx)
- [folder `app/@modal/(.)photo/[id]`](js-app/@root/app/~40modal/~28~2e~29photo/~5bid~5d.md) · [`app/@modal/(.)photo/[id]/page.tsx`](../../app/@modal/%28.%29photo/%5Bid%5D/page.tsx)
- [folder `app/_lib`](js-app/@root/app/_lib.md) · [`app/_lib/page.tsx`](../../app/_lib/page.tsx)
- [folder `app/api`](js-app/@root/app/api.md) · [`app/api/auth/[...all]/route.ts`](../../app/api/auth/%5B...all%5D/route.ts)
- [folder `app/api/auth`](js-app/@root/app/api/auth.md) · [`app/api/auth/[...all]/route.ts`](../../app/api/auth/%5B...all%5D/route.ts)
- [folder `app/api/auth/[...all]`](js-app/@root/app/api/auth/~5b~2e~2e~2eall~5d.md) · [`app/api/auth/[...all]/route.ts`](../../app/api/auth/%5B...all%5D/route.ts)
- [folder `app/api/broken`](js-app/@root/app/api/broken.md) · [`app/api/broken/route.ts`](../../app/api/broken/route.ts)
- [folder `app/api/orders`](js-app/@root/app/api/orders.md) · [`app/api/orders/route.ts`](../../app/api/orders/route.ts)
- [folder `app/blog`](js-app/@root/app/blog.md) · [`app/blog/[slug]/page.tsx`](../../app/blog/%5Bslug%5D/page.tsx)
- [folder `app/blog/[slug]`](js-app/@root/app/blog/~5bslug~5d.md) · [`app/blog/[slug]/page.tsx`](../../app/blog/%5Bslug%5D/page.tsx)
- [folder `components`](js-app/@root/components.md) · [`components/Form.tsx`](../../components/Form.tsx)
- [folder `legacy/pages/api`](js-app/legacy/pages/api.md) · [`legacy/pages/api/hello.ts`](../../legacy/pages/api/hello.ts)
- [folder `legacy/pages/blog`](js-app/legacy/pages/blog.md) · [`legacy/pages/blog/[id].tsx`](../../legacy/pages/blog/%5Bid%5D.tsx)

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot("Next.js app shop · website")
  js_app__legacy("Next.js app legacy · website")
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]
  job__vercel_cron__T2fapi_T2freport>"Vercel cron job /api/report"]
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot
  job__vercel_cron__T2fapi_T2freport --> js_app___Aroot
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [Vercel cron job `/api/orders`](job/vercel-cron-~2fapi~2forders.md) · Vercel cron job. · uses 1, used by 0
- [Vercel cron job `/api/report`](job/vercel-cron-~2fapi~2freport.md) · Vercel cron job. · uses 1, used by 0

### Row 2

- [Next.js app `shop`](js-app/@root.md) · website · The shop on Next.js. · uses 0, used by 2
- [Next.js app `legacy`](js-app/legacy.md) · website · The old shop, on the pages router. · uses 0, used by 0
