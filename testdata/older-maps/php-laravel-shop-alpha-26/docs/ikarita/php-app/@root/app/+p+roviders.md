---
type: Part
title: "service providers app/Providers"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › service providers `app/Providers`

# service providers `app/Providers`

- Kind: service providers
- Code: [`app/Providers/AppServiceProvider.php`](../../../../../app/Providers/AppServiceProvider.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [folder `app/Contracts`](+c+ontracts.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:5`](../../../../../app/Providers/AppServiceProvider.php#L5)
- [folder `app/Services`](+s+ervices.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:6`](../../../../../app/Providers/AppServiceProvider.php#L6)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::this
  php_app___Aroot__app___Ps_Pervices["folder Services"]
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  subgraph php_app___Aroot__app___Pp_Providers ["service providers Providers"]
    php_app___Aroot__app___Pp_Providers___Pa_Ppp_Ps_Pervice_Pp_Provider_T2ephp["PHP file AppServiceProvider.php"]
  end
  php_app___Aroot__app___Pp_Providers___Pa_Ppp_Ps_Pervice_Pp_Provider_T2ephp --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Pp_Providers___Pa_Ppp_Ps_Pervice_Pp_Provider_T2ephp --> php_app___Aroot__app___Ps_Pervices
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Providers/AppServiceProvider.php`](+p+roviders/+a+pp+s+ervice+p+rovider~2ephp.md) · Text of this part for the test. · uses 2, used by 0
