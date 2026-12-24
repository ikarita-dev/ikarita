---
type: Part
title: "templates resources/views/mail"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `resources`](../../resources.md) › [templates `resources/views`](../views.md) › templates `resources/views/mail`

# templates `resources/views/mail`

- Kind: templates
- Code: [`resources/views/mail/`](../../../../../../resources/views/mail/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../../app.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:20`](../../../../../../app/Mail/OrderPaid.php#L20)

## Addresses to check

- `paid-text.blade.php`: approximate: `/pay/{order}/{step?}`
- `paid.blade.php`: approximate: `/pay/{order}/{step?}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources__views__mail["templates mail"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources__views__mail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
