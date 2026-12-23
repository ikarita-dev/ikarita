---
type: Part
title: "PHP file src/Line.php"
description: "One line of an invoice."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `acme/invoices`](../../@root.md) › [folder `src`](../src.md) › PHP file `src/Line.php`

# PHP file `src/Line.php`

- Kind: PHP file
- Code: [`src/Line.php`](../../../../../src/Line.php)

## What it does

> One line of an invoice.

## Entry points and pages

None.

## Uses

- [PHP file `src/Money.php`](+m+oney~2ephp.md) · exact · class `Acme\Invoices\Money` · [`src/Line.php:12`](../../../../../src/Line.php#L12)

## Used by

- [PHP file `src/Invoice.php`](+i+nvoice~2ephp.md) · exact · class `Acme\Invoices\Line` · [`src/Invoice.php:19`](../../../../../src/Invoice.php#L19)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]
  php_app___Aroot__src___Pl_Pine_T2ephp["PHP file Line.php"]:::this
  php_app___Aroot__src___Pm_Poney_T2ephp["PHP file Money.php"]
  php_app___Aroot__src___Pi_Pnvoice_T2ephp --> php_app___Aroot__src___Pl_Pine_T2ephp
  php_app___Aroot__src___Pl_Pine_T2ephp --> php_app___Aroot__src___Pm_Poney_T2ephp
  classDef this stroke-width:3px
```
