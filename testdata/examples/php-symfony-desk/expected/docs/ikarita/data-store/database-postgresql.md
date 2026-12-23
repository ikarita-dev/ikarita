---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`api/composer.json:8`](../../../api/composer.json#L8)

## Used for

`desk › src › Entity ›`

- [PHP file `api/src/Entity/Agent.php`](../php-app/api/src/+e+ntity/+a+gent~2ephp.md): A person who answers tickets. Package `doctrine/orm`.
- [PHP file `api/src/Entity/Ticket.php`](../php-app/api/src/+e+ntity/+t+icket~2ephp.md): One question of a customer, from the first message to the answer. Package `doctrine/orm`.

`desk › src › Repository ›`

- [PHP file `api/src/Repository/TicketRepository.php`](../php-app/api/src/+r+epository/+t+icket+r+epository~2ephp.md): No description yet. Package `doctrine/orm`.

## What it does

- Package: `doctrine/orm ^3.8 in api/composer.json`
- Package: `ext-pdo_pgsql * in api/composer.json`
- engine set in: [`api/composer.json`](../../../api/composer.json)
- Variable with its name: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Symfony app `api`](../php-app/api.md) · exact · package `ext-pdo_pgsql`, package `doctrine/orm`, and 3 relations of parts inside · [`api/composer.json:7`](../../../api/composer.json#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  php_app__api("Symfony app api · website")
  php_app__api --> data_store__database_postgresql
  classDef this stroke-width:3px
```
