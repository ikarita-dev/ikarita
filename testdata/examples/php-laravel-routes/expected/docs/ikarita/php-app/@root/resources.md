---
type: Part
title: "folder resources"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `bakery`](../@root.md) › folder `resources`

# folder `resources`

- Kind: folder
- Code: [`resources/js/Pages/Cakes/Index.vue`](../../../../resources/js/Pages/Cakes/Index.vue)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · approximate · 3 relations of parts inside · [`resources/js/cakes.js:7`](../../../../resources/js/cakes.js#L7)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::this
  php_app___Aroot__app["folder app"]
  php_app___Aroot__resources -.-> php_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources ["folder resources"]
    php_app___Aroot__resources__js["browser code js"]
  end
  php_app___Aroot__resources__js -.-> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `resources/js`](resources/js.md) · No description yet. · uses 1, used by 0
