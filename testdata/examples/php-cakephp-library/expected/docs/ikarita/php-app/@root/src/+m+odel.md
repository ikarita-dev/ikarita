---
type: Part
title: "folder src/Model"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `.`](../../@root.md) › [folder `src`](../src.md) › folder `src/Model`

# folder `src/Model`

- Kind: folder
- Code: [`src/Model/Entity/Book.php`](../../../../../src/Model/Entity/Book.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [CakePHP plugins `plugins`](../plugins.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../src/Model/Table/BooksTable.php#L16)

## Used by

- [CakePHP plugins `plugins`](../plugins.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../../plugins/Fines/src/Controller/FinesController.php#L14)
- [CakePHP controllers `src/Controller`](+c+ontroller.md) · approximate · 2 relations of parts inside · [`src/Controller/BooksController.php:14`](../../../../../src/Controller/BooksController.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
  php_app___Aroot__src___Pm_Podel["folder Model"]:::this
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pm_Podel -.-> php_app___Aroot__plugins
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel ["folder Model"]
    php_app___Aroot__src___Pm_Podel___Pe_Pntity["CakePHP entities Entity"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]
  end
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable -.-> php_app___Aroot__plugins
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [CakePHP entities `src/Model/Entity`](+m+odel/+e+ntity.md) · No description yet. · uses 0, used by 0
- [CakePHP tables `src/Model/Table`](+m+odel/+t+able.md) · No description yet. · uses 1, used by 2
