---
type: Part
title: "folder bin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [command-line program `acme/invoices`](../@root.md) › folder `bin`

# folder `bin`

- Kind: folder
- Code: [`bin/invoices`](../../../../bin/invoices)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `src`](src.md) · exact · 2 relations of parts inside · [`bin/invoices:4`](../../../../bin/invoices#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__bin["folder bin"]:::this
  php_app___Aroot__src["folder src"]
  php_app___Aroot__bin --> php_app___Aroot__src
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__bin ["folder bin"]
    php_app___Aroot__bin__invoices["PHP file invoices"]
  end
  php_app___Aroot__bin__invoices --> php_app___Aroot__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `bin/invoices`](bin/invoices.md) · No description yet. · uses 1, used by 0
