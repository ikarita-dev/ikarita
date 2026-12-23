---
type: Part
title: "folder legacy"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `acme/names`](../@root.md) › folder `legacy`

# folder `legacy`

- Kind: folder
- Code: [`legacy/Old/Mail/Sender.php`](../../../../legacy/Old/Mail/Sender.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](src.md) · exact · 1 relation of a part inside · [`src/Everything.php:20`](../../../../src/Everything.php#L20)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__legacy["folder legacy"]:::this
  php_app___Aroot__src["folder src"]
  php_app___Aroot__src --> php_app___Aroot__legacy
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__legacy ["folder legacy"]
    php_app___Aroot__legacy___Po_Pld["folder Old"]
  end
  php_app___Aroot__src --> php_app___Aroot__legacy___Po_Pld
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `legacy/Old`](legacy/+o+ld.md) · No description yet. · uses 0, used by 1
