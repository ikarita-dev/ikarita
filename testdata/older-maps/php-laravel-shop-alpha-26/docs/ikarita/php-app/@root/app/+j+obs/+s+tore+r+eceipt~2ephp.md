---
type: Part
title: "PHP file app/Jobs/StoreReceipt.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [queued jobs `app/Jobs`](../+j+obs.md) › PHP file `app/Jobs/StoreReceipt.php`

# PHP file `app/Jobs/StoreReceipt.php`

- Kind: PHP file
- Code: [`app/Jobs/StoreReceipt.php`](../../../../../../app/Jobs/StoreReceipt.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> Keeps the PDF of a receipt in the object storage.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../../../../outside-service/service-s3.md) · exact · package `aws/aws-sdk-php` · [`app/Jobs/StoreReceipt.php:5`](../../../../../../app/Jobs/StoreReceipt.php#L5)

## Used by

- [event listeners `app/Listeners`](../+l+isteners.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:6`](../../../../../../app/Listeners/SendReceipt.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp["PHP file StoreReceipt.php"]:::this
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp --> outside_service__service_s3
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
