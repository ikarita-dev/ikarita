---
type: Part
title: "PHP file lib/db.php"
description: "Reads the prices from the database of the shop."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [PHP website `.`](../../@root.md) › [folder `lib`](../lib.md) › PHP file `lib/db.php`

# PHP file `lib/db.php`

- Kind: PHP file
- Code: [`lib/db.php`](../../../../../lib/db.php)

## What it does

> Reads the prices from the database of the shop.

## Entry points and pages

None.

## Uses

- [PHP file `lib/config.php`](config~2ephp.md) · approximate · `require config.php` · [`lib/db.php:3`](../../../../../lib/db.php#L3)

## Used by

- [static folder `web`](../web.md) · exact · 1 relation of a part inside · [`web/index.php:7`](../../../../../web/index.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__lib__config_T2ephp["PHP file config.php"]
  php_app___Aroot__lib__db_T2ephp["PHP file db.php"]:::this
  php_app___Aroot__web["static folder web"]:::outside
  php_app___Aroot__lib__db_T2ephp -.-> php_app___Aroot__lib__config_T2ephp
  php_app___Aroot__web --> php_app___Aroot__lib__db_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
