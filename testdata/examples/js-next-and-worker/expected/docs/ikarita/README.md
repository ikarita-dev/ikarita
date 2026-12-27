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

In [Next.js app `bike-desk`](js-app/@root.md):

- The way in: [folder `app`](js-app/@root/app.md) · URLs: 3
- The code that answers: [folder `app`](js-app/@root/app.md)
- The data: [folder `db`](js-app/@root/db.md)
- The pages: [folder `app`](js-app/@root/app.md)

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

19 of 23 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `app/bikes/page.tsx`](js-app/@root/app/bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../app/bikes/page.tsx)
- [TypeScript file `app/layout.tsx`](js-app/@root/app/layout~2etsx.md) · [`app/layout.tsx`](../../app/layout.tsx)
- [TypeScript file `app/page.tsx`](js-app/@root/app/page~2etsx.md) · [`app/page.tsx`](../../app/page.tsx)
- [TypeScript file `app/repairs/new/actions.ts`](js-app/@root/app/repairs/new/actions~2ets.md) · [`app/repairs/new/actions.ts`](../../app/repairs/new/actions.ts)
- [TypeScript file `app/repairs/new/page.tsx`](js-app/@root/app/repairs/new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../app/repairs/new/page.tsx)
- [TypeScript file `db/client.ts`](js-app/@root/db/client~2ets.md) · [`db/client.ts`](../../db/client.ts)
- [TypeScript file `db/repairs.ts`](js-app/@root/db/repairs~2ets.md) · [`db/repairs.ts`](../../db/repairs.ts)
- [TypeScript file `db/schema.ts`](js-app/@root/db/schema~2ets.md) · [`db/schema.ts`](../../db/schema.ts)
- [TypeScript file `packages/mail/src/index.ts`](js-app/packages-mail/src/index~2ets.md) · [`packages/mail/src/index.ts`](../../packages/mail/src/index.ts)
- [TypeScript file `packages/money/src/index.ts`](js-app/packages-money/src/index~2ets.md) · [`packages/money/src/index.ts`](../../packages/money/src/index.ts)
- [TypeScript file `workers/reminders/src/index.ts`](js-app/workers-reminders/src/index~2ets.md) · [`workers/reminders/src/index.ts`](../../workers/reminders/src/index.ts)
- [TypeScript file `workers/reminders/src/waiting.ts`](js-app/workers-reminders/src/waiting~2ets.md) · [`workers/reminders/src/waiting.ts`](../../workers/reminders/src/waiting.ts)
- [folder `app/bikes`](js-app/@root/app/bikes.md) · [`app/bikes/page.tsx`](../../app/bikes/page.tsx)
- [folder `app/repairs`](js-app/@root/app/repairs.md) · [`app/repairs/new/actions.ts`](../../app/repairs/new/actions.ts)
- [folder `app/repairs/new`](js-app/@root/app/repairs/new.md) · [`app/repairs/new/actions.ts`](../../app/repairs/new/actions.ts)
- [folder `db`](js-app/@root/db.md) · [`db/client.ts`](../../db/client.ts)
- [folder `packages/mail/src`](js-app/packages-mail/src.md) · [`packages/mail/src/index.ts`](../../packages/mail/src/index.ts)
- [folder `packages/money/src`](js-app/packages-money/src.md) · [`packages/money/src/index.ts`](../../packages/money/src/index.ts)
- [folder `workers/reminders/src`](js-app/workers-reminders/src.md) · [`workers/reminders/src/index.ts`](../../workers/reminders/src/index.ts)

## The top of the repository

The top of the repository has 8 parts and 5 relations.

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app___Aroot("Next.js app bike-desk · website")
  js_app__packages_mail("library packages/mail")
  js_app__packages_money("library packages/money")
  js_app__workers_reminders("Worker workers/reminders")
  data_store__kv__Psent[("KV namespace SENT")]
  outside_service__service_resend[/"email service Resend"/]
  job__cron_trigger_reminders --> js_app__workers_reminders
  js_app___Aroot --> data_store__database_postgresql
  js_app___Aroot --> js_app__packages_money
  js_app__packages_mail --> outside_service__service_resend
  js_app__workers_reminders --> js_app__packages_mail
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows. The jobs are in the first rows.

### Row 1

- [cron trigger `reminders`](job/cron-trigger-reminders.md) · Cron trigger. · uses 1, used by 0

### Row 2

- [Next.js app `bike-desk`](js-app/@root.md) · website · The bikes and the repairs of a small workshop. · uses 2, used by 0
- [Worker `workers/reminders`](js-app/workers-reminders.md) · Sends a reminder for each repair that waits for its owner. Runs each morning. · uses 1, used by 1

### Row 3

- [library `packages/mail`](js-app/packages-mail.md) · Sends one e-mail with Resend. · uses 1, used by 1
- [library `packages/money`](js-app/packages-money.md) · Shows an amount in euros. · uses 0, used by 1

### Row 4

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
- [KV namespace `SENT`](data-store/kv-+sent.md) · KV namespace: binding `SENT`. · uses 0, used by 0

### Row 5

- [email service `Resend`](outside-service/service-resend.md) · Email service. · uses 0, used by 1
