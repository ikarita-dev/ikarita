---
type: Part
title: "JavaScript file assets/app.js"
description: "Starts the pages of the library."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `library`](../../@root.md) › [browser code `assets`](../assets.md) › JavaScript file `assets/app.js`

# JavaScript file `assets/app.js`

- Kind: JavaScript file
- Code: [`assets/app.js`](../../../../../assets/app.js)

## What it does

> Starts the pages of the library.

## Entry points and pages

None.

## Uses

- [folder `assets/loans`](loans.md) · exact · 1 relation of a part inside · [`assets/app.js:2`](../../../../../assets/app.js#L2)
- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · package `@stripe/stripe-js` · [`assets/app.js:3`](../../../../../assets/app.js#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__assets__app_T2ejs["JavaScript file app.js"]:::this
  php_app___Aroot__assets__loans["folder loans"]
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app___Aroot__assets__app_T2ejs --> php_app___Aroot__assets__loans
  php_app___Aroot__assets__app_T2ejs --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
