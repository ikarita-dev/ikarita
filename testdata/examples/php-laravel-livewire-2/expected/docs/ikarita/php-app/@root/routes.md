---
type: Part
title: "routes routes"
description: "Routes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `harbour-tours`](../@root.md) › routes `routes`

# routes `routes`

- Kind: routes
- Code: [`routes/web.php`](../../../../routes/web.php)

## What it does

- URLs: `4, 3 of them under /tours`

## Entry points and pages

- REST `GET /` · [`routes/web.php:8`](../../../../routes/web.php#L8)
- Page `harbour.blade.php` · [`resources/views/harbour.blade.php`](../../../../resources/views/harbour.blade.php)

## Uses

- [folder `app`](app.md) · exact · 3 relations of parts inside · [`routes/web.php:11`](../../../../routes/web.php#L11)
- [templates `resources/views`](resources-views.md) · exact · shows `harbour.blade.php` · [`routes/web.php:8`](../../../../routes/web.php#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]
  php_app___Aroot__routes["routes routes"]:::this
  php_app___Aroot__resources_views["templates resources/views"]
  php_app___Aroot__routes --> php_app___Aroot__app
  php_app___Aroot__routes --> php_app___Aroot__resources_views
  classDef this stroke-width:3px
```
