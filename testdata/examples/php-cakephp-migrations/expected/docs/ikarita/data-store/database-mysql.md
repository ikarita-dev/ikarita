---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`src/Model/Table/ConcertsTable.php:5`](../../../src/Model/Table/ConcertsTable.php#L5)

## Used for

`choir › src › Model › Table ›`

- [PHP file `src/Model/Table/ConcertsTable.php`](../php-app/@root/src/+m+odel/+t+able/+c+oncerts+t+able~2ephp.md): The concerts, with their day. Package `cakephp/cakephp`.
- [PHP file `src/Model/Table/SongsTable.php`](../php-app/@root/src/+m+odel/+t+able/+s+ongs+t+able~2ephp.md): The songs that the choir knows. Package `cakephp/cakephp`.

## What it does

- Package: `cakephp/cakephp in composer.json`
- engine by default (the environment can change it): [`config/app.php:7`](../../../config/app.php#L7)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [CakePHP app `choir`](../php-app/@root.md) · exact · 2 relations of parts inside · [`src/Model/Table/ConcertsTable.php:5`](../../../src/Model/Table/ConcertsTable.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  php_app___Aroot("CakePHP app choir · website")
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```
