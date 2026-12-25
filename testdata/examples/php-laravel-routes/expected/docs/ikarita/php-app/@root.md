---
type: Part
title: "Laravel app bakery"
description: "The orders of a bakery: the shop, its API and the oven."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `bakery`

# Laravel app `bakery`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `inertiajs/inertia-laravel`, `laravel/framework`, `vite`, `vue`

## What it does

The `description` in `composer.json`: The orders of a bakery: the shop, its API and the oven.

Not on the map: 1 configuration file.

## Entry points and pages

- REST `ANY /debug` · [PHP file `app/Http/Controllers/PayController.php`](@root/app/+h+ttp/+c+ontrollers/+p+ay+c+ontroller~2ephp.md) · [`app/Http/Controllers/PayController.php:18`](../../../app/Http/Controllers/PayController.php#L18)
- REST `DELETE /cakes/{cake}` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:45`](../../../app/Http/Controllers/CakeController.php#L45)
- REST `DELETE /line-items/{line_item}` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../app/Http/Controllers/OrderController.php#L19)
- REST `GET /` · [routes `routes`](@root/routes.md) · [`routes/web.php:11`](../../../routes/web.php#L11)
- REST `GET /*` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:55`](../../../app/Http/Controllers/CakeController.php#L55)
- REST `GET /about` · [routes `routes`](@root/routes.md) · [`routes/web.php:12`](../../../routes/web.php#L12)
- REST `GET /admin/orders` · [PHP file `app/Http/Controllers/Admin/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OrderController.php:10`](../../../app/Http/Controllers/Admin/OrderController.php#L10)
- REST `GET /admin/oven` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:9`](../../../app/Http/Controllers/Admin/OvenController.php#L9)
- REST `GET /admin/oven/edit` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:14`](../../../app/Http/Controllers/Admin/OvenController.php#L14)
- REST `GET /api/cakes` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:13`](../../../app/Http/Controllers/CakeController.php#L13)
- REST `GET /api/cakes/{cake}` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:28`](../../../app/Http/Controllers/CakeController.php#L28)
- REST `GET /cakes` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:13`](../../../app/Http/Controllers/CakeController.php#L13)
- REST `GET /cakes/create` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:18`](../../../app/Http/Controllers/CakeController.php#L18)
- REST `GET /cakes/{cake}` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:28`](../../../app/Http/Controllers/CakeController.php#L28)
- REST `GET /cakes/{cake}/edit` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:33`](../../../app/Http/Controllers/CakeController.php#L33)
- REST `GET /orders` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:9`](../../../app/Http/Controllers/OrderController.php#L9)
- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../app/Http/Controllers/OrderController.php#L14)
- REST `GET /pay/{order}/{step?}` · [PHP file `app/Http/Controllers/PayController.php`](@root/app/+h+ttp/+c+ontrollers/+p+ay+c+ontroller~2ephp.md) · [`app/Http/Controllers/PayController.php:13`](../../../app/Http/Controllers/PayController.php#L13)
- REST `GET /team` · [routes `routes`](@root/routes.md) · [`routes/web.php:13`](../../../routes/web.php#L13)
- REST `GET /up` · [`bootstrap/app.php:7`](../../../bootstrap/app.php#L7)
- REST `GET /…/map` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:50`](../../../app/Http/Controllers/CakeController.php#L50)
- REST `PATCH /admin/orders/{order}` · [PHP file `app/Http/Controllers/Admin/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OrderController.php:15`](../../../app/Http/Controllers/Admin/OrderController.php#L15)
- REST `PATCH /admin/oven` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:19`](../../../app/Http/Controllers/Admin/OvenController.php#L19)
- REST `PATCH /cakes/{cake}` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:38`](../../../app/Http/Controllers/CakeController.php#L38)
- REST `POST /cakes` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:23`](../../../app/Http/Controllers/CakeController.php#L23)
- REST `POST /kitchen/oven/{oven}/open` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:24`](../../../app/Http/Controllers/Admin/OvenController.php#L24)
- REST `POST /pay/{order}/{step?}` · [PHP file `app/Http/Controllers/PayController.php`](@root/app/+h+ttp/+c+ontrollers/+p+ay+c+ontroller~2ephp.md) · [`app/Http/Controllers/PayController.php:13`](../../../app/Http/Controllers/PayController.php#L13)
- REST `PUT /admin/oven` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:19`](../../../app/Http/Controllers/Admin/OvenController.php#L19)
- REST `PUT /cakes/{cake}` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`app/Http/Controllers/CakeController.php:38`](../../../app/Http/Controllers/CakeController.php#L38)
- CLI `orders:close` · [PHP file `app/Console/Commands/CloseOrders.php`](@root/app/+c+onsole/+c+ommands/+c+lose+o+rders~2ephp.md) · [`app/Console/Commands/CloseOrders.php:11`](../../../app/Console/Commands/CloseOrders.php#L11)
- CLI `oven:clean` · [routes `routes`](@root/routes.md) · [`routes/console.php:5`](../../../routes/console.php#L5)
- CLI `oven:heat` · [PHP file `app/Console/Commands/HeatOven.php`](@root/app/+c+onsole/+c+ommands/+h+eat+o+ven~2ephp.md) · [`app/Console/Commands/HeatOven.php:9`](../../../app/Console/Commands/HeatOven.php#L9)
- Page `Cakes/Index.vue` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`resources/js/Pages/Cakes/Index.vue`](../../../resources/js/Pages/Cakes/Index.vue)
- Page `Team.vue` · [routes `routes`](@root/routes.md) · [`resources/js/Pages/Team.vue`](../../../resources/js/Pages/Team.vue)
- Page `cakes/form.blade.php` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`resources/views/cakes/form.blade.php`](../../../resources/views/cakes/form.blade.php)
- Page `cakes/gone.blade.php` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`resources/views/cakes/gone.blade.php`](../../../resources/views/cakes/gone.blade.php)
- Page `cakes/old.blade.php` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`resources/views/cakes/old.blade.php`](../../../resources/views/cakes/old.blade.php)
- Page `cakes/show.blade.php` · [PHP file `app/Http/Controllers/CakeController.php`](@root/app/+h+ttp/+c+ontrollers/+c+ake+c+ontroller~2ephp.md) · [`resources/views/cakes/show.blade.php`](../../../resources/views/cakes/show.blade.php)
- Page `home.blade.php` · [routes `routes`](@root/routes.md) · [`resources/views/home.blade.php`](../../../resources/views/home.blade.php)
- Page `mail/paid-text.blade.php` · [PHP file `app/Mail/OrderPaid.php`](@root/app/+m+ail/+o+rder+p+aid~2ephp.md) · [`resources/views/mail/paid-text.blade.php`](../../../resources/views/mail/paid-text.blade.php)
- Page `mail/paid.blade.php` · [PHP file `app/Mail/OrderPaid.php`](@root/app/+m+ail/+o+rder+p+aid~2ephp.md) · [`resources/views/mail/paid.blade.php`](../../../resources/views/mail/paid.blade.php)
- Page `orders/index.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/index.blade.php`](../../../resources/views/orders/index.blade.php)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../resources/views/orders/show.blade.php)
- Page `pages/about.blade.php` · [routes `routes`](@root/routes.md) · [`resources/views/pages/about.blade.php`](../../../resources/views/pages/about.blade.php)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`app/Models/Cake.php:5`](../../../app/Models/Cake.php#L5)
- [Composer package `packages/loyalty`](packages-loyalty.md) · exact · package dependency · [`composer.json:7`](../../../composer.json#L7)

## Used by

None.

## Addresses to check

- `bootstrap/app.php`: `/up`
- `routes/kitchen.php`: `/kitchen/oven/{oven}/open`
- `routes/web.php`: More than 16 routes

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app___Aroot("Laravel app bakery · website"):::this
  php_app__packages_loyalty("Composer package packages/loyalty · library")
  php_app___Aroot --> data_store__database_postgresql
  php_app___Aroot --> php_app__packages_loyalty
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph php_app___Aroot ["Laravel app bakery · website"]
    php_app___Aroot__resources["folder resources"]
    php_app___Aroot__app["folder app"]
    php_app___Aroot__routes["routes routes"]
  end
  php_app___Aroot__resources -.-> php_app___Aroot__app
  php_app___Aroot__app --> data_store__database_postgresql
  php_app___Aroot__app --> php_app___Aroot__resources
  php_app___Aroot__routes --> php_app___Aroot__resources
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `routes`](@root/routes.md) · Routes. · uses 2, used by 0

### Row 2

- [folder `resources`](@root/resources.md) · No description yet. · uses 1, used by 2
- [folder `app`](@root/app.md) · No description yet. · uses 2, used by 2
