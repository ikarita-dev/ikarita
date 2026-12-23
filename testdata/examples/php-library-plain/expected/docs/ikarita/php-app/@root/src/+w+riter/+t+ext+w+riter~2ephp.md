---
type: Part
title: "PHP file src/Writer/TextWriter.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [command-line program `acme/invoices`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Writer`](../+w+riter.md) › PHP file `src/Writer/TextWriter.php`

# PHP file `src/Writer/TextWriter.php`

- Kind: PHP file
- Code: [`src/Writer/TextWriter.php`](../../../../../../src/Writer/TextWriter.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PHP file `src/Invoice.php`](../+i+nvoice~2ephp.md) · exact · class `Acme\Invoices\Invoice` · [`src/Writer/TextWriter.php:7`](../../../../../../src/Writer/TextWriter.php#L7)
- [PHP file `src/Writer.php`](../+w+riter~2ephp.md) · exact · class `Acme\Invoices\Writer` · [`src/Writer/TextWriter.php:7`](../../../../../../src/Writer/TextWriter.php#L7)

## Used by

- [folder `bin`](../../bin.md) · exact · 1 relation of a part inside · [`bin/invoices:5`](../../../../../../bin/invoices#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]:::outside
  php_app___Aroot__src___Pw_Priter_T2ephp["PHP file Writer.php"]:::outside
  php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp["PHP file TextWriter.php"]:::this
  php_app___Aroot__bin["folder bin"]:::outside
  php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp --> php_app___Aroot__src___Pw_Priter_T2ephp
  php_app___Aroot__bin --> php_app___Aroot__src___Pw_Priter___Pt_Pext_Pw_Priter_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
