---
type: Part
title: "folder web/src"
description: "Loads each file of the forms."
x-ikarita-format: "1"
---

[Map](../../README.md) › [library `web`](../web.md) › folder `web/src`

# folder `web/src`

- Kind: folder
- Code: [`web/src/index.ts`](../../../../web/src/index.ts)

## What it does

> Loads each file of the forms.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`web/src/pay.ts:2`](../../../../web/src/pay.ts#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__web__src["folder src"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app__web__src --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 9 parts inside, 1 related part outside and 9 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `web/src/index.ts`](src/index~2ets.md) · Loads each file of the forms. · uses 8, used by 0

### Row 2

- [TypeScript file `web/src/bun.ts`](src/bun~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/deno.ts`](src/deno~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/destructure.ts`](src/destructure~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/meta.ts`](src/meta~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/not.ts`](src/not~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/pay.ts`](src/pay~2ets.md) · Uses the payment service. · uses 1, used by 1

### Row 3

- [TypeScript file `web/src/process.ts`](src/process~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/worker.ts`](src/worker~2ets.md) · No description in the code. · uses 0, used by 1
