---
type: Part
title: "Next.js app shop"
description: "The shop on Next.js."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `shop`

# Next.js app `shop`

- Kind: Next.js app
- Output: website
- Code: [`package.json`](../../../package.json)
- Tags: `next`, `react`

## What it does

The `description` in `package.json`: The shop on Next.js.

## Entry points and pages

- REST `GET /api/auth/[...all]` · [TypeScript file `app/api/auth/[...all]/route.ts`](@root/app/api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts:3`](../../../app/api/auth/%5B...all%5D/route.ts#L3)
- REST `GET /api/orders` · [TypeScript file `app/api/orders/route.ts`](@root/app/api/orders/route~2ets.md) · [`app/api/orders/route.ts:1`](../../../app/api/orders/route.ts#L1)
- REST `POST /api/auth/[...all]` · [TypeScript file `app/api/auth/[...all]/route.ts`](@root/app/api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts:3`](../../../app/api/auth/%5B...all%5D/route.ts#L3)
- REST `POST /api/orders` · [TypeScript file `app/api/orders/route.ts`](@root/app/api/orders/route~2ets.md) · [`app/api/orders/route.ts:5`](../../../app/api/orders/route.ts#L5)
- Page `/` · [TypeScript file `app/page.tsx`](@root/app/page~2etsx.md) · [`app/page.tsx`](../../../app/page.tsx)
- Page `/blog/[slug]` · [TypeScript file `app/blog/[slug]/page.tsx`](@root/app/blog/~5bslug~5d/page~2etsx.md) · [`app/blog/[slug]/page.tsx`](../../../app/blog/%5Bslug%5D/page.tsx)
- Page `/cart` · [TypeScript file `app/(shop)/cart/page.tsx`](@root/app/~28shop~29/cart/page~2etsx.md) · [`app/(shop)/cart/page.tsx`](../../../app/%28shop%29/cart/page.tsx)
- Page `/docs/[[...path]]` · [folder `app`](@root/app.md) · [`app/docs/[[...path]]/page.mdx`](../../../app/docs/%5B%5B...path%5D%5D/page.mdx)
- Page `/help/forms/contact.html` · [static folder `public`](@root/public.md) · [`public/help/forms/contact.html`](../../../public/help/forms/contact.html)

## Uses

None.

## Used by

- [Vercel cron job `/api/orders`](../job/vercel-cron-~2fapi~2forders.md) · exact · 1 relation of a part inside · [`vercel.json:3`](../../../vercel.json#L3)
- [Vercel cron job `/api/report`](../job/vercel-cron-~2fapi~2freport.md) · exact · runs `/api/report` · [`vercel.json:4`](../../../vercel.json#L4)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Next.js app shop · website"):::this
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]
  job__vercel_cron__T2fapi_T2freport>"Vercel cron job /api/report"]
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot
  job__vercel_cron__T2fapi_T2freport --> js_app___Aroot
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  subgraph js_app___Aroot ["Next.js app shop · website"]
    js_app___Aroot__app["folder app"]
    js_app___Aroot__components["folder components"]
    js_app___Aroot__public["static folder public"]
  end
  js_app___Aroot__app --> js_app___Aroot__components
  js_app___Aroot__components -.-> js_app___Aroot__app
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app`](@root/app.md) · No description in the code. · uses 1, used by 2
- [static folder `public`](@root/public.md) · Static folder: files `1 .html`. · uses 0, used by 0

### Row 2

- [folder `components`](@root/components.md) · No description in the code. · uses 1, used by 1
