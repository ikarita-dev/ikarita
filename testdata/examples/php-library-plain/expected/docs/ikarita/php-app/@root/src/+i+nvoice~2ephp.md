---
type: Part
title: "PHP file src/Invoice.php"
description: "The lines that a customer pays, and their sum."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `acme/invoices`](../../@root.md) › [folder `src`](../src.md) › PHP file `src/Invoice.php`

# PHP file `src/Invoice.php`

- Kind: PHP file
- Code: [`src/Invoice.php`](../../../../../src/Invoice.php)

## What it does

> The lines that a customer pays, and their sum.

## Entry points and pages

None.

## Uses

- [PHP file `src/Line.php`](+l+ine~2ephp.md) · exact · class `Acme\Invoices\Line` · [`src/Invoice.php:19`](../../../../../src/Invoice.php#L19)
- [PHP file `src/Money.php`](+m+oney~2ephp.md) · exact · class `Acme\Invoices\Money` · [`src/Invoice.php:17`](../../../../../src/Invoice.php#L17)

## Used by

- [PHP file `src/Writer.php`](+w+riter~2ephp.md) · exact · class `Acme\Invoices\Invoice` · [`src/Writer.php:12`](../../../../../src/Writer.php#L12)
- [folder `bin`](../bin.md) · exact · 1 relation of a part inside · [`bin/invoices:4`](../../../../../bin/invoices#L4)
- [folder `src/Writer`](+w+riter.md) · exact · 1 relation of a part inside · [`src/Writer/TextWriter.php:7`](../../../../../src/Writer/TextWriter.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]:::this
  php_app___Aroot__src___Pl_Pine_T2ephp["PHP file Line.php"]
  php_app___Aroot__src___Pm_Poney_T2ephp["PHP file Money.php"]
  php_app___Aroot__src___Pw_Priter_T2ephp["PHP file Writer.php"]
  php_app___Aroot__bin["folder bin"]:::outside
  php_app___Aroot__src___Pw_Priter["folder Writer"]
  php_app___Aroot__src___Pi_Pnvoice_T2ephp --> php_app___Aroot__src___Pl_Pine_T2ephp
  php_app___Aroot__src___Pi_Pnvoice_T2ephp --> php_app___Aroot__src___Pm_Poney_T2ephp
  php_app___Aroot__src___Pw_Priter_T2ephp --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__bin --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  php_app___Aroot__src___Pw_Priter --> php_app___Aroot__src___Pi_Pnvoice_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
