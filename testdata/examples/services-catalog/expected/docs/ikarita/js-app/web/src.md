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

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph js_app__web__src ["folder src"]
    js_app__web__src__mail_T2ets["TypeScript file mail.ts"]
    js_app__web__src__main_T2ets["TypeScript file main.ts"]
    js_app__web__src__pay_T2ets["TypeScript file pay.ts"]
    js_app__web__src__track_T2ets["TypeScript file track.ts"]
  end
  js_app__web__src__main_T2ets --> js_app__web__src__mail_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__pay_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__track_T2ets
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `web/src/main.ts`](src/main~2ets.md) · The start of the shop website. · uses 3, used by 0

### Row 2

- [TypeScript file `web/src/mail.ts`](src/mail~2ets.md) · Sends the mail of an order. · uses 0, used by 1
- [TypeScript file `web/src/pay.ts`](src/pay~2ets.md) · Takes the payment of an order. · uses 0, used by 1
- [TypeScript file `web/src/track.ts`](src/track~2ets.md) · Counts the visits of the shop. · uses 0, used by 1
