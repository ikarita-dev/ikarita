---
type: Part
title: "templates resources/views"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `resources`](../resources.md) › templates `resources/views`

# templates `resources/views`

- Kind: templates
- Code: [`resources/views/orders/show.blade.php`](../../../../../resources/views/orders/show.blade.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:16`](../../../../../app/Http/Controllers/OrderController.php#L16)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources__views["templates views"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources__views ["templates views"]
    php_app___Aroot__resources__views__orders["templates orders"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources__views__orders
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `resources/views/orders`](views/orders.md) · Templates: files `1 .php`. · uses 0, used by 1
