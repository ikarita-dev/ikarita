---
type: Part
title: "Symfony app api"
description: "The help desk: customers write tickets and agents answer them."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony app `api`

# Symfony app `api`

- Kind: Symfony app
- Output: website
- Code: [`api/composer.json`](../../../api/composer.json)
- Tags: `doctrine/orm`, `symfony/framework-bundle`, `symfony/messenger`

## What it does

The `description` in `composer.json`: The help desk: customers write tickets and agents answer them.

Not on the map: 1 test, 1 script, 2 configuration files.

## Entry points and pages

- REST `POST /tickets/{id}/close` · [PHP file `api/src/Controller/TicketController.php`](api/src/+c+ontroller/+t+icket+c+ontroller~2ephp.md) · [`api/src/Controller/TicketController.php:22`](../../../api/src/Controller/TicketController.php#L22)
- Page `ticket/show.html.twig` · [PHP file `api/src/Controller/TicketController.php`](api/src/+c+ontroller/+t+icket+c+ontroller~2ephp.md) · [`api/templates/ticket/show.html.twig`](../../../api/templates/ticket/show.html.twig)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `ext-pdo_pgsql`, package `doctrine/orm`, and 3 relations of parts inside · [`api/composer.json:7`](../../../api/composer.json#L7)
- [email service `Postmark`](../outside-service/service-postmark.md) · exact · package `symfony/postmark-mailer` · [`api/composer.json:12`](../../../api/composer.json#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app__api("Symfony app api · website"):::this
  outside_service__service_postmark[/"email service Postmark"/]
  php_app__api --> data_store__database_postgresql
  php_app__api --> outside_service__service_postmark
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph php_app__api ["Symfony app api · website"]
    php_app__api__assets["browser code assets"]
    php_app__api__src["folder src"]
  end
  php_app__api__src --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `api/assets`](api/assets.md) · No description yet. · uses 0, used by 0
- [folder `api/src`](api/src.md) · No description yet. · uses 1, used by 0
