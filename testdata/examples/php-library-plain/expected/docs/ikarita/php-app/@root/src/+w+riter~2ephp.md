---
type: Part
title: "PHP file src/Writer.php"
description: "Turns an invoice into text that a person can read."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `acme/invoices`](../../@root.md) › [folder `src`](../src.md) › PHP file `src/Writer.php`

# PHP file `src/Writer.php`

- Kind: PHP file
- Code: [`src/Writer.php`](../../../../../src/Writer.php)

## What it does

> Turns an invoice into text that a person can read.

## Entry points and pages

None.

## Uses

- [PHP file `src/Invoice.php`](+i+nvoice~2ephp.md) · exact · class `Acme\Invoices\Invoice` · [`src/Writer.php:12`](../../../../../src/Writer.php#L12)

Indirect: 2 more parts, through the parts above.

## Used by

- [folder `src/Writer`](+w+riter.md) · exact · 1 relation of a part inside · [`src/Writer/TextWriter.php:7`](../../../../../src/Writer/TextWriter.php#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]
  php_app___Aroot__src___Pw_Priter_T2ephp["PHP file Writer.php"]:::this
  php_app___Aroot__src___Pw_Priter["folder Writer"]
  php_app___Aroot__src___Pw_Priter_T2ephp --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__src___Pw_Priter --> php_app___Aroot__src___Pw_Priter_T2ephp
  classDef this stroke-width:3px
```
