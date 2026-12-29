---
type: Part
title: "CakePHP tables src/Model/Table"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `choir`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Model`](../+m+odel.md) › CakePHP tables `src/Model/Table`

# CakePHP tables `src/Model/Table`

- Kind: CakePHP tables
- Code: [`src/Model/Table/ConcertsTable.php`](../../../../../../src/Model/Table/ConcertsTable.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`src/Model/Table/ConcertsTable.php:5`](../../../../../../src/Model/Table/ConcertsTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](../+c+ontroller.md) · approximate · 2 relations of parts inside · [`src/Controller/ConcertsController.php:12`](../../../../../../src/Controller/ConcertsController.php#L12)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]:::this
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel___Pt_Pable ["CakePHP tables Table"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pc_Poncerts_Pt_Pable_T2ephp["PHP file ConcertsTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pongs_Pt_Pable_T2ephp["PHP file SongsTable.php"]
  end
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pc_Poncerts_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pongs_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pc_Poncerts_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pongs_Pt_Pable_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Model/Table/ConcertsTable.php`](+t+able/+c+oncerts+t+able~2ephp.md) · The concerts, with their day. · uses 1, used by 1
- [PHP file `src/Model/Table/SongsTable.php`](+t+able/+s+ongs+t+able~2ephp.md) · The songs that the choir knows. · uses 1, used by 1
