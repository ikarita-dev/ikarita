---
type: Part
title: "PHP file travel/app/Services/Weather.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `travel`](../../../travel.md) › [folder `travel/app`](../../app.md) › [folder `travel/app/Services`](../+s+ervices.md) › PHP file `travel/app/Services/Weather.php`

# PHP file `travel/app/Services/Weather.php`

- Kind: PHP file
- Code: [`travel/app/Services/Weather.php`](../../../../../../travel/app/Services/Weather.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Node.js program `guide`](../../../../js-app/guide.md) · approximate · address `GUIDE_URL, default http://127.0.0.1:4100/guide` · [`travel/app/Services/Weather.php:22`](../../../../../../travel/app/Services/Weather.php#L22)
- [web address `weather.acme.io`](../../../../outside-service/web-address-acme.io.md) · approximate · address `weather.acme.io` · [`travel/app/Services/Weather.php:14`](../../../../../../travel/app/Services/Weather.php#L14)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__guide("Node.js program guide"):::outside
  php_app__travel__app___Ps_Pervices___Pw_Peather_T2ephp["PHP file Weather.php"]:::this
  outside_service__web_address_acme_Dio[/"web address weather.acme.io"/]:::outside
  php_app__travel__app___Ps_Pervices___Pw_Peather_T2ephp -.-> js_app__guide
  php_app__travel__app___Ps_Pervices___Pw_Peather_T2ephp -.-> outside_service__web_address_acme_Dio
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
