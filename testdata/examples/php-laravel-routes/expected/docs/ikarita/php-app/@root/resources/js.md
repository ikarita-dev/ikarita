---
type: Part
title: "browser code resources/js"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `bakery`](../../@root.md) › [folder `resources`](../resources.md) › browser code `resources/js`

# browser code `resources/js`

- Kind: browser code
- Code: [`resources/js/Pages/Cakes/Index.vue`](../../../../../resources/js/Pages/Cakes/Index.vue)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `app`](../app.md) · approximate · 3 relations of parts inside · [`resources/js/cakes.js:7`](../../../../../resources/js/cakes.js#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources__js["browser code js"]:::this
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources__js -.-> php_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources__js ["browser code js"]
    php_app___Aroot__resources__js__app_T2ejs["JavaScript file app.js"]
    php_app___Aroot__resources__js__cakes_T2ejs["JavaScript file cakes.js"]
    php_app___Aroot__resources__js___Pp_Pages["folder Pages"]
  end
  php_app___Aroot__resources__js__app_T2ejs --> php_app___Aroot__resources__js__cakes_T2ejs
  php_app___Aroot__resources__js__cakes_T2ejs -.-> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `resources/js/app.js`](js/app~2ejs.md) · No description yet. · uses 1, used by 0
- [folder `resources/js/Pages`](js/+p+ages.md) · No description yet. · uses 0, used by 0

### Row 2

- [JavaScript file `resources/js/cakes.js`](js/cakes~2ejs.md) · No description yet. · uses 1, used by 1
