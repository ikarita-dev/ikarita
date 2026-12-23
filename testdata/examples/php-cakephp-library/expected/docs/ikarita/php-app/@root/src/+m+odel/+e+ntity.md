---
type: Part
title: "CakePHP entities src/Model/Entity"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `.`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Model`](../+m+odel.md) › CakePHP entities `src/Model/Entity`

# CakePHP entities `src/Model/Entity`

- Kind: CakePHP entities
- Code: [`src/Model/Entity/Book.php`](../../../../../../src/Model/Entity/Book.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`src/Model/Entity/Book.php:5`](../../../../../../src/Model/Entity/Book.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pe_Pntity["CakePHP entities Entity"]:::this
  php_app___Aroot__src___Pm_Podel___Pe_Pntity --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app___Aroot__src___Pm_Podel___Pe_Pntity ["CakePHP entities Entity"]
    php_app___Aroot__src___Pm_Podel___Pe_Pntity___Pb_Pook_T2ephp["PHP file Book.php"]
  end
  php_app___Aroot__src___Pm_Podel___Pe_Pntity___Pb_Pook_T2ephp --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Model/Entity/Book.php`](+e+ntity/+b+ook~2ephp.md) · One book, with the number of its copies. · uses 1, used by 0
