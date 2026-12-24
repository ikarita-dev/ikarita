---
type: Part
title: "folder src/Service"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [folder `src`](../src.md) › folder `src/Service`

# folder `src/Service`

- Kind: folder
- Code: [`src/Service/Lender.php`](../../../../../src/Service/Lender.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`src/Service/Lender.php:5`](../../../../../src/Service/Lender.php#L5)
- [folder `src/Model`](+m+odel.md) · approximate · 1 relation of a part inside · [`src/Service/Lender.php:14`](../../../../../src/Service/Lender.php#L14)

## Used by

- [CakePHP controllers `src/Controller`](+c+ontroller.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:5`](../../../../../src/Controller/BooksController.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
  php_app___Aroot__src___Pm_Podel["folder Model"]
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::this
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Ps_Pervice --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  subgraph php_app___Aroot__src___Ps_Pervice ["folder Service"]
    php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp["PHP file Lender.php"]
  end
  php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Service/Lender.php`](+s+ervice/+l+ender~2ephp.md) · Lends one book to one member and writes the loan. · uses 2, used by 1
