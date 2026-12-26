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

In [CakePHP app `bike-workshop`](php-app/@root.md):

- The way in: [routes `config/routes.php`](php-app/@root/config/routes~2ephp.md) · URLs: 13, 5 of them under /repairs
- The code that answers: [CakePHP controllers `src/Controller`](php-app/@root/src/+c+ontroller.md)
- The data: [folder `src/Model`](php-app/@root/src/+m+odel.md)
- The pages: [templates `templates`](php-app/@root/templates.md)
- The files for the browser: [static folder `webroot`](php-app/@root/webroot.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through an association of another table is not in this list.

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
  - [`src/Controller/DeskController.php:19`](../../src/Controller/DeskController.php#L19)
  - [`src/Controller/ReportsController.php:37`](../../src/Controller/ReportsController.php#L37)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`config/app.php:7`](../../config/app.php#L7)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

8 of 18 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `src/Application.php`](php-app/@root/src/+a+pplication~2ephp.md) · [`src/Application.php`](../../src/Application.php)
- [PHP file `src/Controller/AppController.php`](php-app/@root/src/+c+ontroller/+a+pp+c+ontroller~2ephp.md) · [`src/Controller/AppController.php`](../../src/Controller/AppController.php)
- [PHP file `src/Model/Table/SearchTrait.php`](php-app/@root/src/+m+odel/+t+able/+s+earch+t+rait~2ephp.md) · [`src/Model/Table/SearchTrait.php`](../../src/Model/Table/SearchTrait.php)
- [folder `src`](php-app/@root/src.md) · [`src/Application.php`](../../src/Application.php)
- [CakePHP controllers `src/Controller`](php-app/@root/src/+c+ontroller.md) · [`src/Controller/AppController.php`](../../src/Controller/AppController.php)
- [folder `src/Model`](php-app/@root/src/+m+odel.md) · [`src/Model/Table/BikesTable.php`](../../src/Model/Table/BikesTable.php)
- [CakePHP tables `src/Model/Table`](php-app/@root/src/+m+odel/+t+able.md) · [`src/Model/Table/BikesTable.php`](../../src/Model/Table/BikesTable.php)
- [folder `src/Service`](php-app/@root/src/+s+ervice.md) · [`src/Service/RepairClose.php`](../../src/Service/RepairClose.php)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("CakePHP app bike-workshop · website")
  php_app___Aroot --> data_store__database_mysql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [CakePHP app `bike-workshop`](php-app/@root.md) · website · A bike workshop: the bikes, their repairs and their parts. · uses 1, used by 0

### Row 2

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 1
