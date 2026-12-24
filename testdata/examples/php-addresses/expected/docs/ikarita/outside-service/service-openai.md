---
type: Part
title: "AI service OpenAI"
description: "AI service."
x-ikarita-format: "1"
---

[Map](../README.md) › AI service `OpenAI`

# AI service `OpenAI`

- Kind: AI service
- Role: outside service
- Code: [`travel/app/Services/Answers.php:12`](../../../travel/app/Services/Answers.php#L12)

## Used for

`travel › app › Services ›`

- [PHP file `travel/app/Services/Answers.php`](../php-app/travel/app/+s+ervices/+a+nswers~2ephp.md): Answers the questions of a traveller with a model. Address `api.openai.com`.

## What it does

- Host: `api.openai.com`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Laravel app `travel`](../php-app/travel.md) · approximate · 1 relation of a part inside · [`travel/app/Services/Answers.php:12`](../../../travel/app/Services/Answers.php#L12)

## Neighbours

```mermaid
flowchart TB
  php_app__travel("Laravel app travel · website")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  php_app__travel -.-> outside_service__service_openai
  classDef this stroke-width:3px
```
