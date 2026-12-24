---
type: Part
title: "Laravel events app/Events"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › Laravel events `app/Events`

# Laravel events `app/Events`

- Kind: Laravel events
- Code: [`app/Events/OrderPaid.php`](../../../../../app/Events/OrderPaid.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [Eloquent models `app/Models`](+m+odels.md) · exact · 1 relation of a part inside · [`app/Events/OrderPaid.php:5`](../../../../../app/Events/OrderPaid.php#L5)

Indirect: 2 more parts, through the parts above.

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../app/Http/Controllers/OrderController.php#L5)
- [event listeners `app/Listeners`](+l+isteners.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:5`](../../../../../app/Listeners/SendReceipt.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  php_app___Aroot__app___Pe_Pvents --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pe_Pvents
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  subgraph php_app___Aroot__app___Pe_Pvents ["Laravel events Events"]
    php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp["PHP file OrderPaid.php"]
  end
  php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Events/OrderPaid.php`](+e+vents/+o+rder+p+aid~2ephp.md) · Text of this part for the test. · uses 1, used by 2
