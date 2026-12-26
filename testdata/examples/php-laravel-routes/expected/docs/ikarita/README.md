---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## The path of a request

In [Laravel app `bakery`](php-app/@root.md):

- The way in: [routes `routes`](php-app/@root/routes.md) · URLs: 21
- The code that answers: [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md)
- The data: [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md)
- The pages: [folder `resources/js/Pages`](php-app/@root/resources/js/+p+ages.md)
- The pages: [templates `resources/views`](php-app/@root/resources/views.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through an event, a queue or a facade is not in this list.

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- components that a template uses with no import line
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- route files that no code loads by a fixed path
  - [`routes/old.php`](../../routes/old.php)
- routes that a package adds
  - [`routes/web.php:36`](../../routes/web.php#L36)
- routes whose controller is not on the map
  - [`routes/web.php:35`](../../routes/web.php#L35)
- routes whose path is not a fixed text
  - [`routes/web.php:34`](../../routes/web.php#L34)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`.env.example:1`](../../.env.example#L1)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- views with a name that is not a fixed text
  - [`app/Http/Controllers/CakeController.php:42`](../../app/Http/Controllers/CakeController.php#L42)

## Descriptions

24 of 32 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `resources/js/app.js`](php-app/@root/resources/js/app~2ejs.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [JavaScript file `resources/js/cakes.js`](php-app/@root/resources/js/cakes~2ejs.md) · [`resources/js/cakes.js`](../../resources/js/cakes.js)
- [folder `resources`](php-app/@root/resources.md) · [`resources/js/Pages/Cakes/Index.vue`](../../resources/js/Pages/Cakes/Index.vue)
- [browser code `resources/js`](php-app/@root/resources/js.md) · [`resources/js/Pages/Cakes/Index.vue`](../../resources/js/Pages/Cakes/Index.vue)
- [folder `resources/js/Pages`](php-app/@root/resources/js/+p+ages.md) · [`resources/js/Pages/Cakes/Index.vue`](../../resources/js/Pages/Cakes/Index.vue)
- [folder `resources/js/Pages/Cakes`](php-app/@root/resources/js/+p+ages/+c+akes.md) · [`resources/js/Pages/Cakes/Index.vue`](../../resources/js/Pages/Cakes/Index.vue)
- [PHP file `app/Console/Commands/HeatOven.php`](php-app/@root/app/+c+onsole/+c+ommands/+h+eat+o+ven~2ephp.md) · [`app/Console/Commands/HeatOven.php`](../../app/Console/Commands/HeatOven.php)
- [PHP file `app/Http/Controllers/Admin/OrderController.php`](php-app/@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OrderController.php`](../../app/Http/Controllers/Admin/OrderController.php)
- [PHP file `app/Http/Controllers/Admin/OvenController.php`](php-app/@root/app/+h+ttp/+c+ontrollers/+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php`](../../app/Http/Controllers/Admin/OvenController.php)
- [PHP file `app/Http/Controllers/Controller.php`](php-app/@root/app/+h+ttp/+c+ontrollers/+c+ontroller~2ephp.md) · [`app/Http/Controllers/Controller.php`](../../app/Http/Controllers/Controller.php)
- [PHP file `app/Http/Controllers/OrderController.php`](php-app/@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php`](../../app/Http/Controllers/OrderController.php)
- [PHP file `app/Models/Cake.php`](php-app/@root/app/+m+odels/+c+ake~2ephp.md) · [`app/Models/Cake.php`](../../app/Models/Cake.php)
- [PHP file `app/Models/Order.php`](php-app/@root/app/+m+odels/+o+rder~2ephp.md) · [`app/Models/Order.php`](../../app/Models/Order.php)
- [PHP file `packages/loyalty/src/LoyaltyServiceProvider.php`](php-app/packages-loyalty/src/+l+oyalty+s+ervice+p+rovider~2ephp.md) · [`packages/loyalty/src/LoyaltyServiceProvider.php`](../../packages/loyalty/src/LoyaltyServiceProvider.php)
- [PHP file `packages/loyalty/src/PointsController.php`](php-app/packages-loyalty/src/+p+oints+c+ontroller~2ephp.md) · [`packages/loyalty/src/PointsController.php`](../../packages/loyalty/src/PointsController.php)
- [folder `app`](php-app/@root/app.md) · [`app/Console/Commands/CloseOrders.php`](../../app/Console/Commands/CloseOrders.php)
- [folder `app/Console`](php-app/@root/app/+c+onsole.md) · [`app/Console/Commands/CloseOrders.php`](../../app/Console/Commands/CloseOrders.php)
- [Artisan commands `app/Console/Commands`](php-app/@root/app/+c+onsole/+c+ommands.md) · [`app/Console/Commands/CloseOrders.php`](../../app/Console/Commands/CloseOrders.php)
- [folder `app/Http`](php-app/@root/app/+h+ttp.md) · [`app/Http/Controllers/Admin/OrderController.php`](../../app/Http/Controllers/Admin/OrderController.php)
- [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md) · [`app/Http/Controllers/Admin/OrderController.php`](../../app/Http/Controllers/Admin/OrderController.php)
- [folder `app/Http/Controllers/Admin`](php-app/@root/app/+h+ttp/+c+ontrollers/+a+dmin.md) · [`app/Http/Controllers/Admin/OrderController.php`](../../app/Http/Controllers/Admin/OrderController.php)
- [Laravel mails `app/Mail`](php-app/@root/app/+m+ail.md) · [`app/Mail/OrderPaid.php`](../../app/Mail/OrderPaid.php)
- [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md) · [`app/Models/Cake.php`](../../app/Models/Cake.php)
- [folder `packages/loyalty/src`](php-app/packages-loyalty/src.md) · [`packages/loyalty/src/LoyaltyServiceProvider.php`](../../packages/loyalty/src/LoyaltyServiceProvider.php)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app___Aroot("Laravel app bakery · website")
  php_app__packages_loyalty("Composer package packages/loyalty · library")
  php_app___Aroot --> data_store__database_postgresql
  php_app___Aroot --> php_app__packages_loyalty
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Laravel app `bakery`](php-app/@root.md) · website · The orders of a bakery: the shop, its API and the oven. · uses 2, used by 0

### Row 2

- [Composer package `packages/loyalty`](php-app/packages-loyalty.md) · library · The points that a customer gets for each cake. · uses 0, used by 1

### Row 3

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
