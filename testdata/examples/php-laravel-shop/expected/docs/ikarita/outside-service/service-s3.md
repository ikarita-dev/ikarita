---
type: Part
title: "object storage S3 storage"
description: "Object storage."
x-ikarita-format: "1"
---

[Map](../README.md) › object storage `S3 storage`

# object storage `S3 storage`

- Kind: object storage
- Role: outside service
- Code: [`composer.json:7`](../../../composer.json#L7)

## Used for

`shop › app › Jobs ›`

- [PHP file `app/Jobs/StoreReceipt.php`](../php-app/@root/app/+j+obs/+s+tore+r+eceipt~2ephp.md): Keeps the PDF of a receipt in the object storage. Package `aws/aws-sdk-php`.

## What it does

- Package: `aws/aws-sdk-php ^3.300 in composer.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `shop`](../php-app/@root.md) · exact · package `aws/aws-sdk-php`, and 1 relation of a part inside · [`composer.json:7`](../../../composer.json#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Laravel app shop · website")
  outside_service__service_s3[/"object storage S3 storage"/]:::this
  php_app___Aroot --> outside_service__service_s3
  classDef this stroke-width:3px
```
