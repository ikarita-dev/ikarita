---
type: Part
title: "queued jobs app/Jobs"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › queued jobs `app/Jobs`

# queued jobs `app/Jobs`

- Kind: queued jobs
- Code: [`app/Jobs/StoreReceipt.php`](../../../../../app/Jobs/StoreReceipt.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../../../outside-service/service-s3.md) · exact · 1 relation of a part inside · [`app/Jobs/StoreReceipt.php:5`](../../../../../app/Jobs/StoreReceipt.php#L5)

## Used by

- [event listeners `app/Listeners`](+l+isteners.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:6`](../../../../../app/Listeners/SendReceipt.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]:::this
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  php_app___Aroot__app___Pj_Pobs --> outside_service__service_s3
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  subgraph php_app___Aroot__app___Pj_Pobs ["queued jobs Jobs"]
    php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp["PHP file StoreReceipt.php"]
  end
  php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp --> outside_service__service_s3
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Jobs/StoreReceipt.php`](+j+obs/+s+tore+r+eceipt~2ephp.md) · Text of this part for the test. · uses 1, used by 1
