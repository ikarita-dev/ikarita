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

In [Next.js app `bike-workshop`](js-app/@root.md):

- The way in: [Proxy `proxy.ts`](js-app/@root/proxy~2ets.md)
- The way in: [folder `app`](js-app/@root/app.md) · URLs: 12, 3 of them under /repairs
- The code that answers: [folder `app`](js-app/@root/app.md)
- The data: [folder `db`](js-app/@root/db.md)
- The pages: [folder `app`](js-app/@root/app.md)
- The pages: [folder `components`](js-app/@root/components.md)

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
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

18 of 48 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `components/price.tsx`](js-app/@root/components/price~2etsx.md) · [`components/price.tsx`](../../components/price.tsx)
- [TypeScript file `components/repair-status.tsx`](js-app/@root/components/repair~2dstatus~2etsx.md) · [`components/repair-status.tsx`](../../components/repair-status.tsx)
- [folder `app/api`](js-app/@root/app/api.md) · [`app/api/bikes/route.ts`](../../app/api/bikes/route.ts)
- [folder `app/api/bikes`](js-app/@root/app/api/bikes.md) · [`app/api/bikes/route.ts`](../../app/api/bikes/route.ts)
- [folder `app/api/payments`](js-app/@root/app/api/payments.md) · [`app/api/payments/route.ts`](../../app/api/payments/route.ts)
- [folder `app/bikes`](js-app/@root/app/bikes.md) · [`app/bikes/[id]/page.tsx`](../../app/bikes/%5Bid%5D/page.tsx)
- [folder `app/bikes/[id]`](js-app/@root/app/bikes/~5bid~5d.md) · [`app/bikes/[id]/page.tsx`](../../app/bikes/%5Bid%5D/page.tsx)
- [folder `app/customers`](js-app/@root/app/customers.md) · [`app/customers/[id]/page.tsx`](../../app/customers/%5Bid%5D/page.tsx)
- [folder `app/customers/[id]`](js-app/@root/app/customers/~5bid~5d.md) · [`app/customers/[id]/page.tsx`](../../app/customers/%5Bid%5D/page.tsx)
- [folder `app/invoices`](js-app/@root/app/invoices.md) · [`app/invoices/[id]/actions.ts`](../../app/invoices/%5Bid%5D/actions.ts)
- [folder `app/invoices/[id]`](js-app/@root/app/invoices/~5bid~5d.md) · [`app/invoices/[id]/actions.ts`](../../app/invoices/%5Bid%5D/actions.ts)
- [folder `app/login`](js-app/@root/app/login.md) · [`app/login/actions.ts`](../../app/login/actions.ts)
- [folder `app/repairs`](js-app/@root/app/repairs.md) · [`app/repairs/[id]/actions.ts`](../../app/repairs/%5Bid%5D/actions.ts)
- [folder `app/repairs/[id]`](js-app/@root/app/repairs/~5bid~5d.md) · [`app/repairs/[id]/actions.ts`](../../app/repairs/%5Bid%5D/actions.ts)
- [folder `app/repairs/new`](js-app/@root/app/repairs/new.md) · [`app/repairs/new/actions.ts`](../../app/repairs/new/actions.ts)
- [folder `components`](js-app/@root/components.md) · [`components/bike-search.tsx`](../../components/bike-search.tsx)
- [folder `db`](js-app/@root/db.md) · [`db/bikes.ts`](../../db/bikes.ts)
- [folder `lib`](js-app/@root/lib.md) · [`lib/mail.ts`](../../lib/mail.ts)

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app___Aroot("Next.js app bike-workshop · website")
  outside_service__service_smtp[/"e-mail server SMTP"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  js_app___Aroot --> data_store__database_postgresql
  js_app___Aroot --> outside_service__service_smtp
  js_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Next.js app `bike-workshop`](js-app/@root.md) · website · The repairs, the bikes and the invoices of a small bike workshop. · uses 3, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1

### Row 3

- [e-mail server `SMTP`](outside-service/service-smtp.md) · E-mail server. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
