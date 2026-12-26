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

In [Laravel app `shop`](php-app/@root.md):

- The way in: [routes `routes`](php-app/@root/routes.md) · URLs: 2
- The code that answers: [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md)
- The data: [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md)
- The pages: [templates `resources/views`](php-app/@root/resources/views.md)
- The files for the browser: [static folder `public`](php-app/@root/public.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a relation of another model, an event, a queue or a facade is not in this list.

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`.env.example:2`](../../.env.example#L2)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

21 of 31 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `resources/js/app.js`](php-app/@root/resources/js/app~2ejs.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [JavaScript file `resources/js/cart.js`](php-app/@root/resources/js/cart~2ejs.md) · [`resources/js/cart.js`](../../resources/js/cart.js)
- [folder `resources`](php-app/@root/resources.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [browser code `resources/js`](php-app/@root/resources/js.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [PHP file `app/Http/Controllers/Controller.php`](php-app/@root/app/+h+ttp/+c+ontrollers/+c+ontroller~2ephp.md) · [`app/Http/Controllers/Controller.php`](../../app/Http/Controllers/Controller.php)
- [PHP file `app/Listeners/SendReceipt.php`](php-app/@root/app/+l+isteners/+s+end+r+eceipt~2ephp.md) · [`app/Listeners/SendReceipt.php`](../../app/Listeners/SendReceipt.php)
- [PHP file `app/Models/Customer.php`](php-app/@root/app/+m+odels/+c+ustomer~2ephp.md) · [`app/Models/Customer.php`](../../app/Models/Customer.php)
- [PHP file `app/Providers/AppServiceProvider.php`](php-app/@root/app/+p+roviders/+a+pp+s+ervice+p+rovider~2ephp.md) · [`app/Providers/AppServiceProvider.php`](../../app/Providers/AppServiceProvider.php)
- [PHP file `app/Services/Billing/Receipt.php`](php-app/@root/app/+s+ervices/+b+illing/+r+eceipt~2ephp.md) · [`app/Services/Billing/Receipt.php`](../../app/Services/Billing/Receipt.php)
- [folder `app`](php-app/@root/app.md) · [`app/Contracts/Gateway.php`](../../app/Contracts/Gateway.php)
- [folder `app/Contracts`](php-app/@root/app/+c+ontracts.md) · [`app/Contracts/Gateway.php`](../../app/Contracts/Gateway.php)
- [Laravel events `app/Events`](php-app/@root/app/+e+vents.md) · [`app/Events/OrderPaid.php`](../../app/Events/OrderPaid.php)
- [folder `app/Http`](php-app/@root/app/+h+ttp.md) · [`app/Http/Controllers/Controller.php`](../../app/Http/Controllers/Controller.php)
- [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md) · [`app/Http/Controllers/Controller.php`](../../app/Http/Controllers/Controller.php)
- [queued jobs `app/Jobs`](php-app/@root/app/+j+obs.md) · [`app/Jobs/StoreReceipt.php`](../../app/Jobs/StoreReceipt.php)
- [event listeners `app/Listeners`](php-app/@root/app/+l+isteners.md) · [`app/Listeners/SendReceipt.php`](../../app/Listeners/SendReceipt.php)
- [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md) · [`app/Models/Customer.php`](../../app/Models/Customer.php)
- [folder `app/Observers`](php-app/@root/app/+o+bservers.md) · [`app/Observers/OrderObserver.php`](../../app/Observers/OrderObserver.php)
- [service providers `app/Providers`](php-app/@root/app/+p+roviders.md) · [`app/Providers/AppServiceProvider.php`](../../app/Providers/AppServiceProvider.php)
- [folder `app/Services`](php-app/@root/app/+s+ervices.md) · [`app/Services/Billing/Receipt.php`](../../app/Services/Billing/Receipt.php)
- [folder `app/Services/Billing`](php-app/@root/app/+s+ervices/+b+illing.md) · [`app/Services/Billing/Receipt.php`](../../app/Services/Billing/Receipt.php)

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("Laravel app shop · website")
  outside_service__service_s3[/"object storage S3 storage"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  php_app___Aroot --> data_store__database_mysql
  php_app___Aroot --> outside_service__service_s3
  php_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Laravel app `shop`](php-app/@root.md) · website · Orders and receipts for small sellers. · uses 3, used by 0

### Row 2

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 1

### Row 3

- [object storage `S3 storage`](outside-service/service-s3.md) · Object storage. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
