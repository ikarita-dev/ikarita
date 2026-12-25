---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`driver/composer.json:7`](../../../driver/composer.json#L7)

## Used for

`driver › src › Entity ›`

- [PHP file `driver/src/Entity/Ship.php`](../php-app/driver/src/+e+ntity/+s+hip~2ephp.md): No description yet. Package `doctrine/orm`.

`fixed › app › Models ›`

- [PHP file `fixed/app/Models/Tree.php`](../php-app/fixed/app/+m+odels/+t+ree~2ephp.md): No description yet. Package `laravel/framework`.

`plain ›`

- [PHP file `plain/db.php`](../php-app/plain/db~2ephp.md): No description yet. Package `ext-pdo_mysql`.

## What it does

- Package: `doctrine/orm ^3.8 in driver/composer.json`
- Package: `ext-pdo_mysql in plain/db.php`
- Package: `laravel/framework in fixed/composer.json`
- engine set in: [`driver/config/packages/doctrine.yaml:3`](../../../driver/config/packages/doctrine.yaml#L3)
- engine set in: [`fixed/config/database.php:3`](../../../fixed/config/database.php#L3)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Symfony app `driver`](../php-app/driver.md) · exact · package `doctrine/orm`, and 1 relation of a part inside · [`driver/composer.json:7`](../../../driver/composer.json#L7)
- [Laravel app `fixed`](../php-app/fixed.md) · exact · 1 relation of a part inside · [`fixed/app/Models/Tree.php:5`](../../../fixed/app/Models/Tree.php#L5)
- [PHP website `plain`](../php-app/plain.md) · exact · 1 relation of a part inside · [`plain/db.php:3`](../../../plain/db.php#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  php_app__driver("Symfony app driver · website")
  php_app__fixed("Laravel app fixed · website")
  php_app__plain("PHP website plain")
  php_app__driver --> data_store__database_mysql
  php_app__fixed --> data_store__database_mysql
  php_app__plain --> data_store__database_mysql
  classDef this stroke-width:3px
```
