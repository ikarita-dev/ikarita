---
type: Part
title: "TypeScript file web/src/mail.ts"
description: "Sends the mail of an order."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `web`](../../web.md) › [folder `web/src`](../src.md) › TypeScript file `web/src/mail.ts`

# TypeScript file `web/src/mail.ts`

- Kind: TypeScript file
- Code: [`web/src/mail.ts`](../../../../../web/src/mail.ts)

## What it does

> Sends the mail of an order.

## Entry points and pages

None.

## Uses

- [e-mail server `SMTP`](../../../outside-service/service-smtp.md) · exact · package `nodemailer` · [`web/src/mail.ts:2`](../../../../../web/src/mail.ts#L2)

## Used by

- [TypeScript file `web/src/main.ts`](main~2ets.md) · exact · import · [`web/src/main.ts:5`](../../../../../web/src/main.ts#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__web__src__mail_T2ets["TypeScript file mail.ts"]:::this
  js_app__web__src__main_T2ets["TypeScript file main.ts"]
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  js_app__web__src__mail_T2ets --> outside_service__service_smtp
  js_app__web__src__main_T2ets --> js_app__web__src__mail_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
