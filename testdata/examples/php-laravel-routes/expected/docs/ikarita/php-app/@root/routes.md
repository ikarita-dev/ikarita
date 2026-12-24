---
type: Part
title: "routes routes"
description: "Routes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `bakery`](../@root.md) › routes `routes`

# routes `routes`

- Kind: routes
- Code: [`routes/api.php`](../../../../routes/api.php)

## What it does

- URLs: `22`

## Entry points and pages

- REST `GET /` · [`routes/web.php:11`](../../../../routes/web.php#L11)
- REST `GET /about` · [`routes/web.php:12`](../../../../routes/web.php#L12)
- REST `GET /team` · [`routes/web.php:13`](../../../../routes/web.php#L13)
- CLI `oven:clean` · [`routes/console.php:5`](../../../../routes/console.php#L5)
- Page `Team.vue` · [`resources/js/Pages/Team.vue`](../../../../resources/js/Pages/Team.vue)
- Page `home.blade.php` · [`resources/views/home.blade.php`](../../../../resources/views/home.blade.php)
- Page `pages/about.blade.php` · [`resources/views/pages/about.blade.php`](../../../../resources/views/pages/about.blade.php)

## Uses

- [folder `resources`](resources.md) · exact · 3 relations of parts inside · [`routes/web.php:13`](../../../../routes/web.php#L13)
- [folder `app`](app.md) · exact · 5 relations of parts inside · [`routes/web.php:24`](../../../../routes/web.php#L24)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]
  php_app___Aroot__app["folder app"]
  php_app___Aroot__routes["routes routes"]:::this
  php_app___Aroot__routes --> php_app___Aroot__resources
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef this stroke-width:3px
```
