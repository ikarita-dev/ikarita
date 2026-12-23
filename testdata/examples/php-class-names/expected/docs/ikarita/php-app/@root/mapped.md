---
type: Part
title: "folder mapped"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `acme/names`](../@root.md) › folder `mapped`

# folder `mapped`

- Kind: folder
- Code: [`mapped/things.php`](../../../../mapped/things.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `src`](src.md) · exact · 1 relation of a part inside · [`mapped/things.php:8`](../../../../mapped/things.php#L8)

Indirect: 3 more parts, through the parts above.

## Used by

- [folder `src`](src.md) · exact · 1 relation of a part inside · [`src/Everything.php:7`](../../../../src/Everything.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__mapped["folder mapped"]:::this
  php_app___Aroot__src["folder src"]
  php_app___Aroot__mapped --> php_app___Aroot__src
  php_app___Aroot__src --> php_app___Aroot__mapped
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__mapped ["folder mapped"]
    php_app___Aroot__mapped__things_T2ephp["PHP file things.php"]
  end
  php_app___Aroot__mapped__things_T2ephp --> php_app___Aroot__src
  php_app___Aroot__src --> php_app___Aroot__mapped__things_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `mapped/things.php`](mapped/things~2ephp.md) · A class that only the classmap finds. · uses 1, used by 1
