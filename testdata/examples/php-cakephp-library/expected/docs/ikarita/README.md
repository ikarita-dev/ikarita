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

In [CakePHP app `.`](php-app/@root.md):

- The way in: [routes `config/routes.php`](php-app/@root/config/routes~2ephp.md) · URLs: 1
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
- controllers that no route of the map reaches
  - [`plugins/Fines/src/Controller/FinesController.php:10`](../../plugins/Fines/src/Controller/FinesController.php#L10)
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`config/app.php:8`](../../config/app.php#L8)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

15 of 21 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [CakePHP app `.`](php-app/@root.md) · [`composer.json`](../../composer.json)
- [PHP file `src/Controller/BooksController.php`](php-app/@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php`](../../src/Controller/BooksController.php)
- [PHP file `src/Model/Table/AuthorsTable.php`](php-app/@root/src/+m+odel/+t+able/+a+uthors+t+able~2ephp.md) · [`src/Model/Table/AuthorsTable.php`](../../src/Model/Table/AuthorsTable.php)
- [PHP file `src/Model/Table/LoansTable.php`](php-app/@root/src/+m+odel/+t+able/+l+oans+t+able~2ephp.md) · [`src/Model/Table/LoansTable.php`](../../src/Model/Table/LoansTable.php)
- [CakePHP plugins `plugins`](php-app/@root/plugins.md) · [`plugins/Fines/src/Controller/FinesController.php`](../../plugins/Fines/src/Controller/FinesController.php)
- [folder `plugins/Fines`](php-app/@root/plugins/+f+ines.md) · [`plugins/Fines/src/Controller/FinesController.php`](../../plugins/Fines/src/Controller/FinesController.php)
- [folder `plugins/Fines/src`](php-app/@root/plugins/+f+ines/src.md) · [`plugins/Fines/src/Controller/FinesController.php`](../../plugins/Fines/src/Controller/FinesController.php)
- [folder `plugins/Fines/src/Controller`](php-app/@root/plugins/+f+ines/src/+c+ontroller.md) · [`plugins/Fines/src/Controller/FinesController.php`](../../plugins/Fines/src/Controller/FinesController.php)
- [folder `plugins/Fines/src/Model`](php-app/@root/plugins/+f+ines/src/+m+odel.md) · [`plugins/Fines/src/Model/Table/FinesTable.php`](../../plugins/Fines/src/Model/Table/FinesTable.php)
- [folder `plugins/Fines/src/Model/Table`](php-app/@root/plugins/+f+ines/src/+m+odel/+t+able.md) · [`plugins/Fines/src/Model/Table/FinesTable.php`](../../plugins/Fines/src/Model/Table/FinesTable.php)
- [folder `src`](php-app/@root/src.md) · [`src/Application.php`](../../src/Application.php)
- [CakePHP controllers `src/Controller`](php-app/@root/src/+c+ontroller.md) · [`src/Controller/AppController.php`](../../src/Controller/AppController.php)
- [folder `src/Model`](php-app/@root/src/+m+odel.md) · [`src/Model/Entity/Book.php`](../../src/Model/Entity/Book.php)
- [CakePHP entities `src/Model/Entity`](php-app/@root/src/+m+odel/+e+ntity.md) · [`src/Model/Entity/Book.php`](../../src/Model/Entity/Book.php)
- [CakePHP tables `src/Model/Table`](php-app/@root/src/+m+odel/+t+able.md) · [`src/Model/Table/AuthorsTable.php`](../../src/Model/Table/AuthorsTable.php)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("CakePHP app . · website")
  php_app___Aroot --> data_store__database_mysql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [CakePHP app `.`](php-app/@root.md) · website · No description yet. · uses 1, used by 0

### Row 2

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 1
