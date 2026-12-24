---
type: Part
title: "event listeners app/Listeners"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › event listeners `app/Listeners`

# event listeners `app/Listeners`

- Kind: event listeners
- Code: [`app/Listeners/SendReceipt.php`](../../../../../app/Listeners/SendReceipt.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [Laravel events `app/Events`](+e+vents.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:5`](../../../../../app/Listeners/SendReceipt.php#L5)
- [queued jobs `app/Jobs`](+j+obs.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:6`](../../../../../app/Listeners/SendReceipt.php#L6)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]
  php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::this
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]:::outside
  subgraph php_app___Aroot__app___Pl_Pisteners ["event listeners Listeners"]
    php_app___Aroot__app___Pl_Pisteners___Ps_Pend_Pr_Peceipt_T2ephp["PHP file SendReceipt.php"]
  end
  php_app___Aroot__app___Pl_Pisteners___Ps_Pend_Pr_Peceipt_T2ephp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Pl_Pisteners___Ps_Pend_Pr_Peceipt_T2ephp --> php_app___Aroot__app___Pj_Pobs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Listeners/SendReceipt.php`](+l+isteners/+s+end+r+eceipt~2ephp.md) · Text of this part for the test. · uses 2, used by 0
