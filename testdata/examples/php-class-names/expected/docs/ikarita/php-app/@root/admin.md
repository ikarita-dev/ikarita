---
type: Part
title: "folder admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `acme/names`](../@root.md) › folder `admin`

# folder `admin`

- Kind: folder
- Code: [`admin/User.php`](../../../../admin/User.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](src.md) · exact · 1 relation of a part inside · [`src/Everything.php:5`](../../../../src/Everything.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__admin["folder admin"]:::this
  php_app___Aroot__src["folder src"]
  php_app___Aroot__src --> php_app___Aroot__admin
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__admin ["folder admin"]
    php_app___Aroot__admin___Pu_Pser_T2ephp["PHP file User.php"]
  end
  php_app___Aroot__src --> php_app___Aroot__admin___Pu_Pser_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `admin/User.php`](admin/+u+ser~2ephp.md) · A class in the folder of the longest prefix. · uses 0, used by 1
