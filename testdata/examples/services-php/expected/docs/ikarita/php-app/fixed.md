---
type: Part
title: "Laravel app fixed"
description: "A Laravel app that fixes its engine."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `fixed`

# Laravel app `fixed`

- Kind: Laravel app
- Output: website
- Code: [`fixed/composer.json`](../../../fixed/composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: A Laravel app that fixes its engine.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`fixed/app/Models/Tree.php:5`](../../../fixed/app/Models/Tree.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app__fixed("Laravel app fixed · website"):::this
  php_app__fixed --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app__fixed ["Laravel app fixed · website"]
    php_app__fixed__config["settings config"]
    php_app__fixed__app["folder app"]
  end
  php_app__fixed__app --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `fixed/config`](fixed/config.md) · Settings: files `1 .php`. · uses 0, used by 0
- [folder `fixed/app`](fixed/app.md) · No description yet. · uses 1, used by 0
