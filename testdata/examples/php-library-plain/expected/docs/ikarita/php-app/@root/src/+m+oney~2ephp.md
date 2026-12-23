---
type: Part
title: "PHP file src/Money.php"
description: "An amount in cents."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `acme/invoices`](../../@root.md) › [folder `src`](../src.md) › PHP file `src/Money.php`

# PHP file `src/Money.php`

- Kind: PHP file
- Code: [`src/Money.php`](../../../../../src/Money.php)

## What it does

> An amount in cents.

## Entry points and pages

None.

## Uses

None.

## Used by

- [PHP file `src/Invoice.php`](+i+nvoice~2ephp.md) · exact · class `Acme\Invoices\Money` · [`src/Invoice.php:17`](../../../../../src/Invoice.php#L17)
- [PHP file `src/Line.php`](+l+ine~2ephp.md) · exact · class `Acme\Invoices\Money` · [`src/Line.php:12`](../../../../../src/Line.php#L12)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pi_Pnvoice_T2ephp["PHP file Invoice.php"]
  php_app___Aroot__src___Pl_Pine_T2ephp["PHP file Line.php"]
  php_app___Aroot__src___Pm_Poney_T2ephp["PHP file Money.php"]:::this
  php_app___Aroot__src___Pi_Pnvoice_T2ephp --> php_app___Aroot__src___Pm_Poney_T2ephp
  php_app___Aroot__src___Pl_Pine_T2ephp --> php_app___Aroot__src___Pm_Poney_T2ephp
  classDef this stroke-width:3px
```
