---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`src/Model/Table/BooksTable.php:5`](../../../src/Model/Table/BooksTable.php#L5)

## Used for

`reading-room › src › Model › Table ›`

- [PHP file `src/Model/Table/BooksTable.php`](../php-app/@root/src/+m+odel/+t+able/+b+ooks+t+able~2ephp.md): The table of the books. Package `cakephp/cakephp`.
- [PHP file `src/Model/Table/LoansTable.php`](../php-app/@root/src/+m+odel/+t+able/+l+oans+t+able~2ephp.md): The table of the loans. Package `cakephp/cakephp`.
- [PHP file `src/Model/Table/MembersTable.php`](../php-app/@root/src/+m+odel/+t+able/+m+embers+t+able~2ephp.md): The table of the members. Package `cakephp/cakephp`.

`reading-room › src › Service ›`

- [PHP file `src/Service/Lender.php`](../php-app/@root/src/+s+ervice/+l+ender~2ephp.md): Lends one book to one member and writes the loan. Package `cakephp/cakephp`.

## What it does

- Package: `cakephp/cakephp in composer.json`
- engine by default (the environment can change it): [`config/app.php:4`](../../../config/app.php#L4)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [CakePHP app `reading-room`](../php-app/@root.md) · exact · 4 relations of parts inside · [`src/Model/Table/BooksTable.php:5`](../../../src/Model/Table/BooksTable.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  php_app___Aroot("CakePHP app reading-room · website")
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```
