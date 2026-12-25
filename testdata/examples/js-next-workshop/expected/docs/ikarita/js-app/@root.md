---
type: Part
title: "Next.js app bike-workshop"
description: "The repairs, the bikes and the invoices of a small bike workshop."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `bike-workshop`

# Next.js app `bike-workshop`

- Kind: Next.js app
- Output: website
- Code: [`package.json`](../../../package.json)
- Tags: `drizzle-orm`, `next`, `postgres`, `react`

## What it does

The `description` in `package.json`: The repairs, the bikes and the invoices of a small bike workshop.

Not on the map: 1 configuration file.

## Entry points and pages

- REST `GET /api/bikes` · [TypeScript file `app/api/bikes/route.ts`](@root/app/api/bikes/route~2ets.md) · [`app/api/bikes/route.ts:4`](../../../app/api/bikes/route.ts#L4)
- REST `POST /api/payments` · [TypeScript file `app/api/payments/route.ts`](@root/app/api/payments/route~2ets.md) · [`app/api/payments/route.ts:5`](../../../app/api/payments/route.ts#L5)
- Page `/` · [TypeScript file `app/page.tsx`](@root/app/page~2etsx.md) · [`app/page.tsx`](../../../app/page.tsx)
- Page `/bikes` · [TypeScript file `app/bikes/page.tsx`](@root/app/bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../../app/bikes/page.tsx)
- Page `/bikes/[id]` · [TypeScript file `app/bikes/[id]/page.tsx`](@root/app/bikes/~5bid~5d/page~2etsx.md) · [`app/bikes/[id]/page.tsx`](../../../app/bikes/%5Bid%5D/page.tsx)
- Page `/customers` · [TypeScript file `app/customers/page.tsx`](@root/app/customers/page~2etsx.md) · [`app/customers/page.tsx`](../../../app/customers/page.tsx)
- Page `/customers/[id]` · [TypeScript file `app/customers/[id]/page.tsx`](@root/app/customers/~5bid~5d/page~2etsx.md) · [`app/customers/[id]/page.tsx`](../../../app/customers/%5Bid%5D/page.tsx)
- Page `/invoices/[id]` · [TypeScript file `app/invoices/[id]/page.tsx`](@root/app/invoices/~5bid~5d/page~2etsx.md) · [`app/invoices/[id]/page.tsx`](../../../app/invoices/%5Bid%5D/page.tsx)
- Page `/login` · [TypeScript file `app/login/page.tsx`](@root/app/login/page~2etsx.md) · [`app/login/page.tsx`](../../../app/login/page.tsx)
- Page `/repairs` · [TypeScript file `app/repairs/page.tsx`](@root/app/repairs/page~2etsx.md) · [`app/repairs/page.tsx`](../../../app/repairs/page.tsx)
- Page `/repairs/[id]` · [TypeScript file `app/repairs/[id]/page.tsx`](@root/app/repairs/~5bid~5d/page~2etsx.md) · [`app/repairs/[id]/page.tsx`](../../../app/repairs/%5Bid%5D/page.tsx)
- Page `/repairs/new` · [TypeScript file `app/repairs/new/page.tsx`](@root/app/repairs/new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../../app/repairs/new/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `postgres`, and 8 relations of parts inside · [`package.json:10`](../../../package.json#L10)
- [e-mail server `SMTP`](../outside-service/service-smtp.md) · exact · package `nodemailer`, and 1 relation of a part inside · [`package.json:9`](../../../package.json#L9)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe`, and 1 relation of a part inside · [`package.json:13`](../../../package.json#L13)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app___Aroot("Next.js app bike-workshop · website"):::this
  outside_service__service_smtp[/"e-mail server SMTP"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  js_app___Aroot --> data_store__database_postgresql
  js_app___Aroot --> outside_service__service_smtp
  js_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph js_app___Aroot ["Next.js app bike-workshop · website"]
    js_app___Aroot__proxy_T2ets["TypeScript file proxy.ts"]
    js_app___Aroot__app["folder app"]
    js_app___Aroot__components["folder components"]
    js_app___Aroot__db["folder db"]
    js_app___Aroot__lib["folder lib"]
    js_app___Aroot__public["static folder public"]
  end
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app
  js_app___Aroot__app --> js_app___Aroot__components
  js_app___Aroot__app --> js_app___Aroot__db
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__components -.-> js_app___Aroot__app
  js_app___Aroot__db --> data_store__database_postgresql
  js_app___Aroot__lib --> data_store__database_postgresql
  js_app___Aroot__lib --> js_app___Aroot__db
  js_app___Aroot__lib --> outside_service__service_smtp
  js_app___Aroot__lib --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `proxy.ts`](@root/proxy~2ets.md) · Sends a person with no session to the login page. · uses 1, used by 0
- [static folder `public`](@root/public.md) · Static folder: files `1 .svg`. · uses 0, used by 0

### Row 2

- [folder `app`](@root/app.md) · Folder. · uses 3, used by 2

### Row 3

- [folder `components`](@root/components.md) · No description yet. · uses 1, used by 1
- [folder `db`](@root/db.md) · No description yet. · uses 1, used by 2
- [folder `lib`](@root/lib.md) · No description yet. · uses 4, used by 1
