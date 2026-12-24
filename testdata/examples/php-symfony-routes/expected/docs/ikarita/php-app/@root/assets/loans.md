---
type: Part
title: "folder assets/loans"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `library`](../../@root.md) › [browser code `assets`](../assets.md) › folder `assets/loans`

# folder `assets/loans`

- Kind: folder
- Code: [`assets/loans/index.js`](../../../../../assets/loans/index.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `src`](../src.md) · approximate · 1 relation of a part inside · [`assets/loans/index.js:3`](../../../../../assets/loans/index.js#L3)

## Used by

- [JavaScript file `assets/app.js`](app~2ejs.md) · exact · 1 relation of a part inside · [`assets/app.js:2`](../../../../../assets/app.js#L2)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__assets__app_T2ejs["JavaScript file app.js"]
  php_app___Aroot__assets__loans["folder loans"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__assets__app_T2ejs --> php_app___Aroot__assets__loans
  php_app___Aroot__assets__loans -.-> php_app___Aroot__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__assets__app_T2ejs["JavaScript file app.js"]:::outside
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__assets__loans ["folder loans"]
    php_app___Aroot__assets__loans__index_T2ejs["JavaScript file index.js"]
  end
  php_app___Aroot__assets__app_T2ejs --> php_app___Aroot__assets__loans__index_T2ejs
  php_app___Aroot__assets__loans__index_T2ejs -.-> php_app___Aroot__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `assets/loans/index.js`](loans/index~2ejs.md) · No description yet. · uses 1, used by 1
