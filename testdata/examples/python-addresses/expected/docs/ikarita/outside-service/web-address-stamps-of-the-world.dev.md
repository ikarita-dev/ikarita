---
type: Part
title: "web address api.stamps-of-the-world.dev"
description: "Web address."
x-ikarita-format: "1"
---

[Map](../README.md) › web address `api.stamps-of-the-world.dev`

# web address `api.stamps-of-the-world.dev`

- Kind: web address
- Role: outside service
- Code: [`web/postcards/printer.py:30`](../../../web/postcards/printer.py#L30)

## Used for

`postcards › postcards ›`

- [Python file `web/postcards/printer.py`](../python-app/web/postcards/printer~2epy.md): Sends a card to the printer. Address `api.stamps-of-the-world.dev`.

## What it does

- Host: `api.stamps-of-the-world.dev`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [FastAPI app `web`](../python-app/web.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:30`](../../../web/postcards/printer.py#L30)

## Neighbours

```mermaid
flowchart TB
  python_app__web("FastAPI app web · website")
  outside_service__web_address_stamps_of_the_world_Ddev[/"web address api.stamps-of-the-world.dev"/]:::this
  python_app__web -.-> outside_service__web_address_stamps_of_the_world_Ddev
  classDef this stroke-width:3px
```
