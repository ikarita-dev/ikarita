---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)

## Used for

`. › plugins › Fines › src › Model › Table ›`

- [PHP file `plugins/Fines/src/Model/Table/FinesTable.php`](../php-app/@root/plugins/+f+ines/src/+m+odel/+t+able/+f+ines+t+able~2ephp.md): The money that a reader owes for a late book. Package `cakephp/cakephp`.

`. › src › Model › Entity ›`

- [PHP file `src/Model/Entity/Book.php`](../php-app/@root/src/+m+odel/+e+ntity/+b+ook~2ephp.md): One book, with the number of its copies. Package `cakephp/cakephp`.

`. › src › Model › Table ›`

- [PHP file `src/Model/Table/AuthorsTable.php`](../php-app/@root/src/+m+odel/+t+able/+a+uthors+t+able~2ephp.md): No description yet. Package `cakephp/cakephp`.
- [PHP file `src/Model/Table/BooksTable.php`](../php-app/@root/src/+m+odel/+t+able/+b+ooks+t+able~2ephp.md): The books of the library, with their authors and their loans. Package `cakephp/cakephp`.
- [PHP file `src/Model/Table/LoansTable.php`](../php-app/@root/src/+m+odel/+t+able/+l+oans+t+able~2ephp.md): No description yet. Package `cakephp/cakephp`.

## What it does

- Package: `cakephp/cakephp in composer.json`
- engine by default (the environment can change it): [`config/app.php:8`](../../../config/app.php#L8)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [CakePHP app `.`](../php-app/@root.md) · exact · 5 relations of parts inside · [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  php_app___Aroot("CakePHP app . · website")
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```
