---
type: Part
title: "folder app"
description: "Folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-workshop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/api/bikes/route.ts`](../../../../app/api/bikes/route.ts)

## What it does

- URLs: `12, 3 of them under /repairs`

## Entry points and pages

- REST `GET /api/bikes` · [TypeScript file `app/api/bikes/route.ts`](app/api/bikes/route~2ets.md) · [`app/api/bikes/route.ts:4`](../../../../app/api/bikes/route.ts#L4)
- REST `POST /api/payments` · [TypeScript file `app/api/payments/route.ts`](app/api/payments/route~2ets.md) · [`app/api/payments/route.ts:5`](../../../../app/api/payments/route.ts#L5)
- Page `/` · [TypeScript file `app/page.tsx`](app/page~2etsx.md) · [`app/page.tsx`](../../../../app/page.tsx)
- Page `/bikes` · [TypeScript file `app/bikes/page.tsx`](app/bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../../../app/bikes/page.tsx)
- Page `/bikes/[id]` · [TypeScript file `app/bikes/[id]/page.tsx`](app/bikes/~5bid~5d/page~2etsx.md) · [`app/bikes/[id]/page.tsx`](../../../../app/bikes/%5Bid%5D/page.tsx)
- Page `/customers` · [TypeScript file `app/customers/page.tsx`](app/customers/page~2etsx.md) · [`app/customers/page.tsx`](../../../../app/customers/page.tsx)
- Page `/customers/[id]` · [TypeScript file `app/customers/[id]/page.tsx`](app/customers/~5bid~5d/page~2etsx.md) · [`app/customers/[id]/page.tsx`](../../../../app/customers/%5Bid%5D/page.tsx)
- Page `/invoices/[id]` · [TypeScript file `app/invoices/[id]/page.tsx`](app/invoices/~5bid~5d/page~2etsx.md) · [`app/invoices/[id]/page.tsx`](../../../../app/invoices/%5Bid%5D/page.tsx)
- Page `/login` · [TypeScript file `app/login/page.tsx`](app/login/page~2etsx.md) · [`app/login/page.tsx`](../../../../app/login/page.tsx)
- Page `/repairs` · [TypeScript file `app/repairs/page.tsx`](app/repairs/page~2etsx.md) · [`app/repairs/page.tsx`](../../../../app/repairs/page.tsx)
- Page `/repairs/[id]` · [TypeScript file `app/repairs/[id]/page.tsx`](app/repairs/~5bid~5d/page~2etsx.md) · [`app/repairs/[id]/page.tsx`](../../../../app/repairs/%5Bid%5D/page.tsx)
- Page `/repairs/new` · [TypeScript file `app/repairs/new/page.tsx`](app/repairs/new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../../../app/repairs/new/page.tsx)

## Uses

- [folder `components`](components.md) · exact · 7 relations of parts inside · [`app/bikes/[id]/page.tsx:2`](../../../../app/bikes/%5Bid%5D/page.tsx#L2)
- [folder `db`](db.md) · exact · 15 relations of parts inside · [`app/api/bikes/route.ts:2`](../../../../app/api/bikes/route.ts#L2)
- [folder `lib`](lib.md) · exact · 4 relations of parts inside · [`app/api/payments/route.ts:3`](../../../../app/api/payments/route.ts#L3)

Indirect: 3 more parts, through the parts above.

## Used by

- [TypeScript file `proxy.ts`](proxy~2ets.md) · exact · runs `/` · [`proxy.ts`](../../../../proxy.ts)
- [folder `components`](components.md) · approximate · 1 relation of a part inside · [`components/bike-search.tsx:11`](../../../../components/bike-search.tsx#L11)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__proxy_T2ets["TypeScript file proxy.ts"]
  js_app___Aroot__app["folder app"]:::this
  js_app___Aroot__components["folder components"]
  js_app___Aroot__db["folder db"]
  js_app___Aroot__lib["folder lib"]
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app
  js_app___Aroot__app --> js_app___Aroot__components
  js_app___Aroot__app --> js_app___Aroot__db
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__components -.-> js_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 8 parts inside, 3 related parts outside and 15 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/layout.tsx`](app/layout~2etsx.md) · The frame of each page: the name of the workshop and the menu. · uses 0, used by 0
- [TypeScript file `app/page.tsx`](app/page~2etsx.md) · The repairs of today. · uses 2, used by 0
- [folder `app/api`](app/api.md) · No description yet. · uses 2, used by 1
- [folder `app/bikes`](app/bikes.md) · No description yet. · uses 2, used by 0
- [folder `app/customers`](app/customers.md) · No description yet. · uses 1, used by 0
- [folder `app/invoices`](app/invoices.md) · No description yet. · uses 3, used by 0

### Row 2

- [folder `app/login`](app/login.md) · No description yet. · uses 1, used by 0
- [folder `app/repairs`](app/repairs.md) · No description yet. · uses 3, used by 0
