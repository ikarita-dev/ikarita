---
type: Part
title: "PHP file src/ListArgument.php"
description: "Calls a method with the named argument `list`, which PHP accepts: the map reads the whole file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Composer package `acme/parts`](../../@root.md) › [folder `src`](../src.md) › PHP file `src/ListArgument.php`

# PHP file `src/ListArgument.php`

- Kind: PHP file
- Code: [`src/ListArgument.php`](../../../../../src/ListArgument.php)

## What it does

> Calls a method with the named argument `list`, which PHP accepts: the map reads the whole file.

## Entry points and pages

None.

## Uses

- [PHP file `src/Clean.php`](+c+lean~2ephp.md) · exact · class `Acme\Parts\Clean` · [`src/ListArgument.php:10`](../../../../../src/ListArgument.php#L10)
- [PHP file `src/MethodError.php`](+m+ethod+e+rror~2ephp.md) · exact · class `Acme\Parts\MethodError` · [`src/ListArgument.php:10`](../../../../../src/ListArgument.php#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pc_Plean_T2ephp["PHP file Clean.php"]
  php_app___Aroot__src___Pl_Pist_Pa_Prgument_T2ephp["PHP file ListArgument.php"]:::this
  php_app___Aroot__src___Pm_Pethod_Pe_Prror_T2ephp["PHP file MethodError.php"]
  php_app___Aroot__src___Pl_Pist_Pa_Prgument_T2ephp --> php_app___Aroot__src___Pc_Plean_T2ephp
  php_app___Aroot__src___Pl_Pist_Pa_Prgument_T2ephp --> php_app___Aroot__src___Pm_Pethod_Pe_Prror_T2ephp
  classDef this stroke-width:3px
```
