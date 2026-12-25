---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`app/Models/Customer.php:5`](../../../app/Models/Customer.php#L5)

## Used for

`shop › app › Models ›`

- [PHP file `app/Models/Customer.php`](../php-app/@root/app/+m+odels/+c+ustomer~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/Order.php`](../php-app/@root/app/+m+odels/+o+rder~2ephp.md): One purchase of a customer: its lines, its total and its state. Package `laravel/framework`.

## What it does

- Package: `laravel/framework in composer.json`
- engine by default (the environment can change it): [`.env.example:2`](../../../.env.example#L2)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `shop`](../php-app/@root.md) · exact · 2 relations of parts inside · [`app/Models/Customer.php:5`](../../../app/Models/Customer.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  php_app___Aroot("Laravel app shop · website")
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```
