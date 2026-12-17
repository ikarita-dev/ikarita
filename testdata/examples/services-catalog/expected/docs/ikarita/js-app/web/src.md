---
type: Part
title: "folder web/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vite website `web`](../web.md) › folder `web/src`

# folder `web/src`

- Kind: folder
- Code: [`web/src/mail.ts`](../../../../web/src/mail.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [analytics service `PostHog`](../../outside-service/service-posthog.md) · exact · 1 relation of a part inside · [`web/src/track.ts:2`](../../../../web/src/track.ts#L2)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 2 relations of parts inside · [`web/src/main.ts:2`](../../../../web/src/main.ts#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__web__src["folder src"]:::this
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app__web__src --> outside_service__service_posthog
  js_app__web__src --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph js_app__web__src ["folder src"]
    js_app__web__src__mail_T2ets["TypeScript file mail.ts"]
    js_app__web__src__main_T2ets["TypeScript file main.ts"]
    js_app__web__src__pay_T2ets["TypeScript file pay.ts"]
    js_app__web__src__track_T2ets["TypeScript file track.ts"]
  end
  js_app__web__src__main_T2ets --> js_app__web__src__mail_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__pay_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__track_T2ets
  js_app__web__src__main_T2ets --> outside_service__service_stripe
  js_app__web__src__pay_T2ets --> outside_service__service_stripe
  js_app__web__src__track_T2ets --> outside_service__service_posthog
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `web/src/main.ts`](src/main~2ets.md) · The start of the shop website. · uses 4, used by 0

### Row 2

- [TypeScript file `web/src/mail.ts`](src/mail~2ets.md) · Sends the mail of an order. · uses 0, used by 1
- [TypeScript file `web/src/pay.ts`](src/pay~2ets.md) · Takes the payment of an order. · uses 1, used by 1
- [TypeScript file `web/src/track.ts`](src/track~2ets.md) · Counts the visits of the shop. · uses 1, used by 1
