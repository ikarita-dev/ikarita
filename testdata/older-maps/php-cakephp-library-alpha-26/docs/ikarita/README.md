---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.1.0-alpha.26"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- classes and functions that a service container, a facade, a hook or a name in a string gives
- controllers that no route of the map reaches
  - [`plugins/Fines/src/Controller/FinesController.php:10`](../../plugins/Fines/src/Controller/FinesController.php#L10)
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`config/app.php:8`](../../config/app.php#L8)
- the difference between a read and a write

## Descriptions

0 of 21 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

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

- [CakePHP app `.`](php-app/@root.md) · website · Text of this part for the test. · uses 1, used by 0

### Row 2

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 1
