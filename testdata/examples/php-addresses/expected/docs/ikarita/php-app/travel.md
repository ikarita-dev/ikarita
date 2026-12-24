---
type: Part
title: "Laravel app travel"
description: "The trips of a small travel shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `travel`

# Laravel app `travel`

- Kind: Laravel app
- Output: website
- Code: [`travel/composer.json`](../../../travel/composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: The trips of a small travel shop.

## Entry points and pages

None.

## Uses

- [Node.js program `guide`](../js-app/guide.md) · approximate · 1 relation of a part inside · [`travel/app/Services/Weather.php:22`](../../../travel/app/Services/Weather.php#L22)
- [cloud service `Google APIs`](../outside-service/service-google.md) · approximate · address `maps.googleapis.com` · [`travel/config/services.php:5`](../../../travel/config/services.php#L5)
- [AI service `OpenAI`](../outside-service/service-openai.md) · approximate · 1 relation of a part inside · [`travel/app/Services/Answers.php:12`](../../../travel/app/Services/Answers.php#L12)
- [web address `weather.acme.io`](../outside-service/web-address-acme.io.md) · approximate · 1 relation of a part inside · [`travel/app/Services/Weather.php:14`](../../../travel/app/Services/Weather.php#L14)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__guide("Node.js program guide")
  php_app__travel("Laravel app travel · website"):::this
  outside_service__service_google[/"cloud service Google APIs"/]
  outside_service__service_openai[/"AI service OpenAI"/]
  outside_service__web_address_acme_Dio[/"web address weather.acme.io"/]
  php_app__travel -.-> js_app__guide
  php_app__travel -.-> outside_service__service_google
  php_app__travel -.-> outside_service__service_openai
  php_app__travel -.-> outside_service__web_address_acme_Dio
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  js_app__guide("Node.js program guide"):::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__web_address_acme_Dio[/"web address weather.acme.io"/]:::outside
  subgraph php_app__travel ["Laravel app travel · website"]
    php_app__travel__config["settings config"]
    php_app__travel__app["folder app"]
  end
  php_app__travel__app -.-> js_app__guide
  php_app__travel__app -.-> outside_service__service_openai
  php_app__travel__app -.-> outside_service__web_address_acme_Dio
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `travel/config`](travel/config.md) · Settings: files `1 .php`. · uses 0, used by 0
- [folder `travel/app`](travel/app.md) · No description yet. · uses 3, used by 0
