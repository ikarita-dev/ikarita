---
type: Part
title: "folder lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-workshop`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/mail.ts`](../../../../lib/mail.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`lib/payments.ts:7`](../../../../lib/payments.ts#L7)
- [folder `db`](db.md) · exact · 4 relations of parts inside · [`lib/mail.ts:3`](../../../../lib/mail.ts#L3)
- [e-mail server `SMTP`](../../outside-service/service-smtp.md) · exact · 1 relation of a part inside · [`lib/mail.ts:2`](../../../../lib/mail.ts#L2)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`lib/payments.ts:2`](../../../../lib/payments.ts#L2)

## Used by

- [folder `app`](app.md) · exact · 4 relations of parts inside · [`app/api/payments/route.ts:3`](../../../../app/api/payments/route.ts#L3)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]
  js_app___Aroot__db["folder db"]
  js_app___Aroot__lib["folder lib"]:::this
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__lib --> data_store__database_postgresql
  js_app___Aroot__lib --> js_app___Aroot__db
  js_app___Aroot__lib --> outside_service__service_smtp
  js_app___Aroot__lib --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 5 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph js_app___Aroot__lib ["folder lib"]
    js_app___Aroot__lib__mail_T2ets["TypeScript file mail.ts"]
    js_app___Aroot__lib__payments_T2ets["TypeScript file payments.ts"]
    js_app___Aroot__lib__session_T2ets["TypeScript file session.ts"]
  end
  js_app___Aroot__lib__mail_T2ets --> js_app___Aroot__db
  js_app___Aroot__lib__mail_T2ets --> outside_service__service_smtp
  js_app___Aroot__lib__payments_T2ets --> data_store__database_postgresql
  js_app___Aroot__lib__payments_T2ets --> outside_service__service_stripe
  js_app___Aroot__lib__session_T2ets --> data_store__database_postgresql
  js_app___Aroot__lib__session_T2ets --> js_app___Aroot__db
  js_app___Aroot__app --> js_app___Aroot__lib__mail_T2ets
  js_app___Aroot__app --> js_app___Aroot__lib__payments_T2ets
  js_app___Aroot__app --> js_app___Aroot__lib__session_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `lib/mail.ts`](lib/mail~2ets.md) · The e-mail that says that a bike is ready. · uses 2, used by 1
- [TypeScript file `lib/payments.ts`](lib/payments~2ets.md) · The payment of an invoice with Stripe. · uses 2, used by 1
- [TypeScript file `lib/session.ts`](lib/session~2ets.md) · The session of a mechanic. · uses 2, used by 1
