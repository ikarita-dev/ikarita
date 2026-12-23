---
type: Part
title: "folder legacy/Old/Mail"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Composer package `acme/names`](../../../@root.md) › [folder `legacy`](../../legacy.md) › [folder `legacy/Old`](../+o+ld.md) › folder `legacy/Old/Mail`

# folder `legacy/Old/Mail`

- Kind: folder
- Code: [`legacy/Old/Mail/Sender.php`](../../../../../../legacy/Old/Mail/Sender.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](../../src.md) · exact · 1 relation of a part inside · [`src/Everything.php:20`](../../../../../../src/Everything.php#L20)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__legacy___Po_Pld___Pm_Pail["folder Mail"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__src --> php_app___Aroot__legacy___Po_Pld___Pm_Pail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__legacy___Po_Pld___Pm_Pail ["folder Mail"]
    php_app___Aroot__legacy___Po_Pld___Pm_Pail___Ps_Pender_T2ephp["PHP file Sender.php"]
  end
  php_app___Aroot__src --> php_app___Aroot__legacy___Po_Pld___Pm_Pail___Ps_Pender_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `legacy/Old/Mail/Sender.php`](+m+ail/+s+ender~2ephp.md) · A class with a name from before the namespaces. · uses 0, used by 1
