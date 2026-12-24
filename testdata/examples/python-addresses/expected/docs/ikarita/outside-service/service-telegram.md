---
type: Part
title: "chat service Telegram"
description: "Chat service."
x-ikarita-format: "1"
---

[Map](../README.md) › chat service `Telegram`

# chat service `Telegram`

- Kind: chat service
- Role: outside service
- Code: [`web/postcards/pictures.py:9`](../../../web/postcards/pictures.py#L9)

## Used for

`postcards › postcards ›`

- [Python file `web/postcards/pictures.py`](../python-app/web/postcards/pictures~2epy.md): Asks a model of another company to crop a picture. Address `api.telegram.org`.

## What it does

- Host: `api.telegram.org`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [FastAPI app `web`](../python-app/web.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:9`](../../../web/postcards/pictures.py#L9)

## Neighbours

```mermaid
flowchart TB
  python_app__web("FastAPI app web · website")
  outside_service__service_telegram[/"chat service Telegram"/]:::this
  python_app__web -.-> outside_service__service_telegram
  classDef this stroke-width:3px
```
