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

In [Laravel app `theatre`](php-app/@root.md):

- The way in: [routes `routes`](php-app/@root/routes.md) · URLs: 11, 3 of them under /report
- The code that answers: [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md)
- The data: [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md)
- The pages: [templates `resources/views`](php-app/@root/resources-views.md)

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
- queries of a CakePHP or a Laravel app whose table the code does not name
  - [`app/Http/Controllers/AccountController.php:22`](../../app/Http/Controllers/AccountController.php#L22)
  - [`app/Http/Controllers/ShowController.php:58`](../../app/Http/Controllers/ShowController.php#L58)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`config/database.php:4`](../../config/database.php#L4)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

13 of 21 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `app/Http/Controllers/Controller.php`](php-app/@root/app/+h+ttp/+c+ontrollers/+c+ontroller~2ephp.md) · [`app/Http/Controllers/Controller.php`](../../app/Http/Controllers/Controller.php)
- [PHP file `app/Models/LogEntry.php`](php-app/@root/app/+m+odels/+l+og+e+ntry~2ephp.md) · [`app/Models/LogEntry.php`](../../app/Models/LogEntry.php)
- [PHP file `app/Models/Seat.php`](php-app/@root/app/+m+odels/+s+eat~2ephp.md) · [`app/Models/Seat.php`](../../app/Models/Seat.php)
- [PHP file `app/Models/Setting.php`](php-app/@root/app/+m+odels/+s+etting~2ephp.md) · [`app/Models/Setting.php`](../../app/Models/Setting.php)
- [PHP file `app/Models/Stage.php`](php-app/@root/app/+m+odels/+s+tage~2ephp.md) · [`app/Models/Stage.php`](../../app/Models/Stage.php)
- [PHP file `app/Models/Tag.php`](php-app/@root/app/+m+odels/+t+ag~2ephp.md) · [`app/Models/Tag.php`](../../app/Models/Tag.php)
- [PHP file `app/Models/User.php`](php-app/@root/app/+m+odels/+u+ser~2ephp.md) · [`app/Models/User.php`](../../app/Models/User.php)
- [PHP file `app/helpers.php`](php-app/@root/app/helpers~2ephp.md) · [`app/helpers.php`](../../app/helpers.php)
- [folder `app`](php-app/@root/app.md) · [`app/Actions/SellTicket.php`](../../app/Actions/SellTicket.php)
- [folder `app/Actions`](php-app/@root/app/+a+ctions.md) · [`app/Actions/SellTicket.php`](../../app/Actions/SellTicket.php)
- [folder `app/Http`](php-app/@root/app/+h+ttp.md) · [`app/Http/Controllers/AccountController.php`](../../app/Http/Controllers/AccountController.php)
- [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md) · [`app/Http/Controllers/AccountController.php`](../../app/Http/Controllers/AccountController.php)
- [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md) · [`app/Models/LogEntry.php`](../../app/Models/LogEntry.php)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("Laravel app theatre · website")
  php_app___Aroot --> data_store__database_mysql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Laravel app `theatre`](php-app/@root.md) · website · A theatre: its shows, its seats and its tickets. · uses 1, used by 0

### Row 2

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 1
