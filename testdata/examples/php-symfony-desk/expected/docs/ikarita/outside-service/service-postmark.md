---
type: Part
title: "email service Postmark"
description: "Email service."
x-ikarita-format: "1"
---

[Map](../README.md) › email service `Postmark`

# email service `Postmark`

- Kind: email service
- Role: outside service
- Code: [`api/composer.json:12`](../../../api/composer.json#L12)

## Used for

- [Symfony app `api`](../php-app/api.md): The help desk: customers write tickets and agents answer them. Package `symfony/postmark-mailer`.

## What it does

- Package: `symfony/postmark-mailer ^8 in api/composer.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Symfony app `api`](../php-app/api.md) · exact · package `symfony/postmark-mailer` · [`api/composer.json:12`](../../../api/composer.json#L12)

## Neighbours

```mermaid
flowchart TB
  php_app__api("Symfony app api · website")
  outside_service__service_postmark[/"email service Postmark"/]:::this
  php_app__api --> outside_service__service_postmark
  classDef this stroke-width:3px
```
