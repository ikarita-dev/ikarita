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

In [Laravel app `chosen`](php-app/chosen.md):

- The data: [Eloquent models `chosen/app/Models`](php-app/chosen/app/+m+odels.md)

In [Laravel app `fixed`](php-app/fixed.md):

- The data: [Eloquent models `fixed/app/Models`](php-app/fixed/app/+m+odels.md)

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- cron jobs of the server: no file of the repository declares them
- database packages that do not name their engine
  - [`unknown/src/Entity/Port.php:5`](../../unknown/src/Entity/Port.php#L5)
- entry points of frameworks with no pattern
- environment variables with a name that is not a fixed text
  - [`chosen/config/services.php:3`](../../chosen/config/services.php#L3)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`chosen/.env.example:2`](../../chosen/.env.example#L2)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- the way in of this app: no pattern of this tool knows its routes
  - [`chosen/composer.json`](../../chosen/composer.json)
  - [`fixed/composer.json`](../../fixed/composer.json)

## Descriptions

16 of 24 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP website `plain`](php-app/plain.md) · [`plain/index.php`](../../plain/index.php)
- [PHP file `chosen/app/Models/Bill.php`](php-app/chosen/app/+m+odels/+b+ill~2ephp.md) · [`chosen/app/Models/Bill.php`](../../chosen/app/Models/Bill.php)
- [PHP file `driver/src/Entity/Ship.php`](php-app/driver/src/+e+ntity/+s+hip~2ephp.md) · [`driver/src/Entity/Ship.php`](../../driver/src/Entity/Ship.php)
- [PHP file `fixed/app/Models/Tree.php`](php-app/fixed/app/+m+odels/+t+ree~2ephp.md) · [`fixed/app/Models/Tree.php`](../../fixed/app/Models/Tree.php)
- [PHP file `plain/db.php`](php-app/plain/db~2ephp.md) · [`plain/db.php`](../../plain/db.php)
- [PHP file `plain/index.php`](php-app/plain/index~2ephp.md) · [`plain/index.php`](../../plain/index.php)
- [PHP file `unknown/src/Entity/Port.php`](php-app/unknown/src/+e+ntity/+p+ort~2ephp.md) · [`unknown/src/Entity/Port.php`](../../unknown/src/Entity/Port.php)
- [folder `chosen/app`](php-app/chosen/app.md) · [`chosen/app/Models/Bill.php`](../../chosen/app/Models/Bill.php)
- [Eloquent models `chosen/app/Models`](php-app/chosen/app/+m+odels.md) · [`chosen/app/Models/Bill.php`](../../chosen/app/Models/Bill.php)
- [folder `driver/src`](php-app/driver/src.md) · [`driver/src/Cache.php`](../../driver/src/Cache.php)
- [Doctrine entities `driver/src/Entity`](php-app/driver/src/+e+ntity.md) · [`driver/src/Entity/Ship.php`](../../driver/src/Entity/Ship.php)
- [folder `fixed/app`](php-app/fixed/app.md) · [`fixed/app/Models/Tree.php`](../../fixed/app/Models/Tree.php)
- [Eloquent models `fixed/app/Models`](php-app/fixed/app/+m+odels.md) · [`fixed/app/Models/Tree.php`](../../fixed/app/Models/Tree.php)
- [folder `queue/src`](php-app/queue/src.md) · [`queue/src/Worker.php`](../../queue/src/Worker.php)
- [folder `unknown/src`](php-app/unknown/src.md) · [`unknown/src/Entity/Port.php`](../../unknown/src/Entity/Port.php)
- [Doctrine entities `unknown/src/Entity`](php-app/unknown/src/+e+ntity.md) · [`unknown/src/Entity/Port.php`](../../unknown/src/Entity/Port.php)

## The top of the repository

The top of the repository has 11 parts and 8 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Laravel app `chosen`](php-app/chosen.md) · website · A Laravel app whose .env.example names the engine. · uses 2, used by 0
- [Symfony app `driver`](php-app/driver.md) · website · A Symfony app with a driver in doctrine.yaml, and Redis. · uses 2, used by 0
- [Laravel app `fixed`](php-app/fixed.md) · website · A Laravel app that fixes its engine. · uses 1, used by 0
- [PHP website `plain`](php-app/plain.md) · No description yet. · uses 2, used by 0
- [PHP program `queue`](php-app/queue.md) · A program that uses only the queue of AWS. · uses 1, used by 0
- [Symfony app `unknown`](php-app/unknown.md) · website · A Symfony app that names no engine. · uses 0, used by 0

### Row 2

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 3
- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 2
- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1

### Row 3

- [queue service `Amazon SQS`](outside-service/service-amazon-sqs.md) · Queue service. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
