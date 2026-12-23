---
type: Part
title: "folder more"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `acme/names`](../@root.md) › folder `more`

# folder `more`

- Kind: folder
- Code: [`more/Extra.php`](../../../../more/Extra.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](src.md) · exact · 1 relation of a part inside · [`src/Everything.php:18`](../../../../src/Everything.php#L18)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__more["folder more"]:::this
  php_app___Aroot__src["folder src"]
  php_app___Aroot__src --> php_app___Aroot__more
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__more ["folder more"]
    php_app___Aroot__more___Pe_Pxtra_T2ephp["PHP file Extra.php"]
  end
  php_app___Aroot__src --> php_app___Aroot__more___Pe_Pxtra_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `more/Extra.php`](more/+e+xtra~2ephp.md) · A class in the second folder of the same namespace. · uses 0, used by 1
