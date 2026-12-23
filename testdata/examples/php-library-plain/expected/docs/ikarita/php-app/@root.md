---
type: Part
title: "command-line program acme/invoices"
description: "Makes the invoices of a small company from a list of lines."
x-ikarita-format: "1"
---

[Map](../README.md) › command-line program `acme/invoices`

# command-line program `acme/invoices`

- Kind: command-line program
- Code: [`composer.json`](../../../composer.json)

## What it does

The `description` in `composer.json`: Makes the invoices of a small company from a list of lines.

Not on the map: 1 test, 1 example.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["command-line program acme/invoices"]
    php_app___Aroot__bin["folder bin"]
    php_app___Aroot__src["folder src"]
  end
  php_app___Aroot__bin --> php_app___Aroot__src
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `bin`](@root/bin.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 0, used by 1
