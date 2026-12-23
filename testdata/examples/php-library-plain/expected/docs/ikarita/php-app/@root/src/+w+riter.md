---
type: Part
title: "folder src/Writer"
description: "Turns an invoice into text that a person can read."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `acme/invoices`](../../@root.md) › [folder `src`](../src.md) › folder `src/Writer`

# folder `src/Writer`

- Kind: folder
- Code: [`src/Writer/TextWriter.php`](../../../../../src/Writer/TextWriter.php)

## What it does

> Turns an invoice into text that a person can read.

## Entry points and pages

None.

## Uses

- [PHP file `src/Invoice.php`](+i+nvoice~2ephp.md) · exact · 1 relation of a part inside · [`src/Writer/TextWriter.php:7`](../../../../../src/Writer/TextWriter.php#L7)
- [PHP file `src/Writer.php`](+w+riter~2ephp.md) · exact · 1 relation of a part inside · [`src/Writer/TextWriter.php:7`](../../../../../src/Writer/TextWriter.php#L7)

Indirect: 2 more parts, through the parts above.

## Used by

- [folder `bin`](../bin.md) · exact · 1 relation of a part inside · [`bin/invoices:5`](../../../../../bin/invoices#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]
  php_app___Aroot__src___Pw_Priter_T2ephp["PHP file Writer.php"]
  php_app___Aroot__bin["folder bin"]:::outside
  php_app___Aroot__src___Pw_Priter["folder Writer"]:::this
  php_app___Aroot__bin --> php_app___Aroot__src___Pw_Priter
  php_app___Aroot__src___Pw_Priter --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__src___Pw_Priter --> php_app___Aroot__src___Pw_Priter_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]:::outside
  php_app___Aroot__src___Pw_Priter_T2ephp["PHP file Writer.php"]:::outside
  php_app___Aroot__bin["folder bin"]:::outside
  subgraph php_app___Aroot__src___Pw_Priter ["folder Writer"]
    php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp["PHP file TextWriter.php"]
  end
  php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp --> php_app___Aroot__src___Pw_Priter_T2ephp
  php_app___Aroot__bin --> php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Writer/TextWriter.php`](+w+riter/+t+ext+w+riter~2ephp.md) · No description yet. · uses 2, used by 1
