---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `shop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/(shop)/cart/page.tsx`](../../../../app/%28shop%29/cart/page.tsx)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/auth/[...all]` · [TypeScript file `app/api/auth/[...all]/route.ts`](app/api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts:3`](../../../../app/api/auth/%5B...all%5D/route.ts#L3)
- REST `GET /api/orders` · [TypeScript file `app/api/orders/route.ts`](app/api/orders/route~2ets.md) · [`app/api/orders/route.ts:1`](../../../../app/api/orders/route.ts#L1)
- REST `POST /api/auth/[...all]` · [TypeScript file `app/api/auth/[...all]/route.ts`](app/api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts:3`](../../../../app/api/auth/%5B...all%5D/route.ts#L3)
- REST `POST /api/orders` · [TypeScript file `app/api/orders/route.ts`](app/api/orders/route~2ets.md) · [`app/api/orders/route.ts:5`](../../../../app/api/orders/route.ts#L5)
- Page `/` · [TypeScript file `app/page.tsx`](app/page~2etsx.md) · [`app/page.tsx`](../../../../app/page.tsx)
- Page `/blog/[slug]` · [TypeScript file `app/blog/[slug]/page.tsx`](app/blog/~5bslug~5d/page~2etsx.md) · [`app/blog/[slug]/page.tsx`](../../../../app/blog/%5Bslug%5D/page.tsx)
- Page `/cart` · [TypeScript file `app/(shop)/cart/page.tsx`](app/~28shop~29/cart/page~2etsx.md) · [`app/(shop)/cart/page.tsx`](../../../../app/%28shop%29/cart/page.tsx)
- Page `/docs/[[...path]]` · [`app/docs/[[...path]]/page.mdx`](../../../../app/docs/%5B%5B...path%5D%5D/page.mdx)

## Uses

- [folder `components`](components.md) · exact · 2 relations of parts inside · [`app/api/auth/[...all]/route.ts:1`](../../../../app/api/auth/%5B...all%5D/route.ts#L1)

## Used by

- [folder `components`](components.md) · approximate · 1 relation of a part inside · [`components/Form.tsx:5`](../../../../components/Form.tsx#L5)
- [Vercel cron job `/api/orders`](../../job/vercel-cron-~2fapi~2forders.md) · exact · 1 relation of a part inside · [`vercel.json:3`](../../../../vercel.json#L3)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]:::this
  js_app___Aroot__components["folder components"]
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  js_app___Aroot__app --> js_app___Aroot__components
  js_app___Aroot__components -.-> js_app___Aroot__app
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 8 parts inside, 2 related parts outside and 4 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/layout.tsx`](app/layout~2etsx.md) · No description in the code. · uses 0, used by 0
- [TypeScript file `app/page.tsx`](app/page~2etsx.md) · No description in the code. · uses 1, used by 0
- [TypeScript file `app/sitemap.ts`](app/sitemap~2ets.md) · No description in the code. · uses 0, used by 0
- [folder `app/(shop)`](app/~28shop~29.md) · No description in the code. · uses 0, used by 0
- [folder `app/@modal`](app/~40modal.md) · No description in the code. · uses 0, used by 0
- [folder `app/_lib`](app/_lib.md) · No description in the code. · uses 0, used by 0

### Row 2

- [folder `app/api`](app/api.md) · No description in the code. · uses 1, used by 2
- [folder `app/blog`](app/blog.md) · No description in the code. · uses 0, used by 0
