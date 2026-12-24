---
type: Part
title: "browser code assets"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `library`](../@root.md) › browser code `assets`

# browser code `assets`

- Kind: browser code
- Code: [`assets/app.js`](../../../../assets/app.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `src`](src.md) · approximate · 1 relation of a part inside · [`assets/loans/index.js:3`](../../../../assets/loans/index.js#L3)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`assets/app.js:3`](../../../../assets/app.js#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__assets["browser code assets"]:::this
  php_app___Aroot__src["folder src"]
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app___Aroot__assets -.-> php_app___Aroot__src
  php_app___Aroot__assets --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app___Aroot__assets ["browser code assets"]
    php_app___Aroot__assets__app_T2ejs["JavaScript file app.js"]
    php_app___Aroot__assets__loans["folder loans"]
  end
  php_app___Aroot__assets__app_T2ejs --> php_app___Aroot__assets__loans
  php_app___Aroot__assets__app_T2ejs --> outside_service__service_stripe
  php_app___Aroot__assets__loans -.-> php_app___Aroot__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `assets/app.js`](assets/app~2ejs.md) · Starts the pages of the library. · uses 2, used by 0

### Row 2

- [folder `assets/loans`](assets/loans.md) · No description yet. · uses 1, used by 1
