---
type: Part
title: "templates resources/views"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `bakery`](../../@root.md) › [folder `resources`](../resources.md) › templates `resources/views`

# templates `resources/views`

- Kind: templates
- Code: [`resources/views/`](../../../../../resources/views/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../app.md) · exact · 3 relations of parts inside · [`app/Http/Controllers/CakeController.php:20`](../../../../../app/Http/Controllers/CakeController.php#L20)
- [routes `routes`](../routes.md) · exact · shows `home.blade.php`, and 1 relation of a part inside · [`routes/web.php:11`](../../../../../routes/web.php#L11)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `home.blade.php`: `/`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources__views["templates views"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources__views
  php_app___Aroot__routes --> php_app___Aroot__resources__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  subgraph php_app___Aroot__resources__views ["templates views"]
    php_app___Aroot__resources__views__cakes["templates cakes"]
    php_app___Aroot__resources__views__layouts["templates layouts"]
    php_app___Aroot__resources__views__mail["templates mail"]
    php_app___Aroot__resources__views__orders["templates orders"]
    php_app___Aroot__resources__views__pages["templates pages"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources__views__cakes
  php_app___Aroot__app --> php_app___Aroot__resources__views__mail
  php_app___Aroot__app --> php_app___Aroot__resources__views__orders
  php_app___Aroot__routes --> php_app___Aroot__resources__views__pages
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `resources/views/cakes`](views/cakes.md) · Templates: files `5 .php`. · uses 0, used by 1
- [templates `resources/views/layouts`](views/layouts.md) · Templates: files `1 .php`. · uses 0, used by 0
- [templates `resources/views/mail`](views/mail.md) · Templates: files `2 .php`. · uses 0, used by 1
- [templates `resources/views/orders`](views/orders.md) · Templates: files `2 .php`. · uses 0, used by 1
- [templates `resources/views/pages`](views/pages.md) · Templates: files `1 .php`. · uses 0, used by 1
