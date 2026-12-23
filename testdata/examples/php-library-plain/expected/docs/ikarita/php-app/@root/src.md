---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [command-line program `acme/invoices`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Invoice.php`](../../../../src/Invoice.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `bin`](bin.md) · exact · 2 relations of parts inside · [`bin/invoices:4`](../../../../bin/invoices#L4)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__bin["folder bin"]
  php_app___Aroot__src["folder src"]:::this
  php_app___Aroot__bin --> php_app___Aroot__src
  classDef this stroke-width:3px
```

## Inside

This part has 5 parts inside, 1 related part outside and 8 relations.

```mermaid
flowchart TB
  php_app___Aroot__bin["folder bin"]:::outside
  subgraph php_app___Aroot__src ["folder src"]
    php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]
    php_app___Aroot__src___Pl_Pine_T2ephp["PHP file Line.php"]
    php_app___Aroot__src___Pm_Poney_T2ephp["PHP file Money.php"]
    php_app___Aroot__src___Pw_Priter_T2ephp["PHP file Writer.php"]
    php_app___Aroot__src___Pw_Priter["folder Writer"]
  end
  php_app___Aroot__src___Pi_Pnvoice_T2ephp --> php_app___Aroot__src___Pl_Pine_T2ephp
  php_app___Aroot__src___Pi_Pnvoice_T2ephp --> php_app___Aroot__src___Pm_Poney_T2ephp
  php_app___Aroot__src___Pl_Pine_T2ephp --> php_app___Aroot__src___Pm_Poney_T2ephp
  php_app___Aroot__src___Pw_Priter_T2ephp --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__bin --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__bin --> php_app___Aroot__src___Pw_Priter
  php_app___Aroot__src___Pw_Priter --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__src___Pw_Priter --> php_app___Aroot__src___Pw_Priter_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src/Writer`](src/+w+riter.md) · Turns an invoice into text that a person can read. · uses 2, used by 1

### Row 2

- [PHP file `src/Invoice.php`](src/+i+nvoice~2ephp.md) · The lines that a customer pays, and their sum. · uses 2, used by 3
- [PHP file `src/Writer.php`](src/+w+riter~2ephp.md) · Turns an invoice into text that a person can read. · uses 1, used by 1

### Row 3

- [PHP file `src/Line.php`](src/+l+ine~2ephp.md) · One line of an invoice. · uses 1, used by 1
- [PHP file `src/Money.php`](src/+m+oney~2ephp.md) · An amount in cents. · uses 0, used by 2
