---
type: Part
title: "FastAPI app web"
description: "Prints and sends postcards."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `web`

# FastAPI app `web`

- Kind: FastAPI app
- Output: website
- Code: [`web/pyproject.toml`](../../../web/pyproject.toml)
- Tags: `fastapi`

## What it does

The `description` in `pyproject.toml`: Prints and sends postcards.

## Entry points and pages

- REST `POST /cards` · [Python file `web/postcards/main.py`](web/postcards/main~2epy.md) · [`web/postcards/main.py:14`](../../../web/postcards/main.py#L14)

## Uses

- [Flask app `cropper`](cropper.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:10`](../../../web/postcards/pictures.py#L10)
- [AI service `OpenAI`](../outside-service/service-openai.md) · exact · package `openai`, and 1 relation of a part inside · [`web/pyproject.toml:4`](../../../web/pyproject.toml#L4)
- [chat service `Telegram`](../outside-service/service-telegram.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:9`](../../../web/postcards/pictures.py#L9)
- [web address `api.card-printer.dev`](../outside-service/web-address-card-printer.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:10`](../../../web/postcards/printer.py#L10)
- [web address `queue.fast-paper.dev`](../outside-service/web-address-fast-paper.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:16`](../../../web/postcards/printer.py#L16)
- [web address `slow-mail.dev`](../outside-service/web-address-slow-mail.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:32`](../../../web/postcards/printer.py#L32)
- [web address `models.small-lab.dev`](../outside-service/web-address-small-lab.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:5`](../../../web/postcards/pictures.py#L5)
- [web address `api.stamps-of-the-world.dev`](../outside-service/web-address-stamps-of-the-world.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:30`](../../../web/postcards/printer.py#L30)

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 8 related parts outside and 8 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/postcards`](web/postcards.md) · No description yet. · uses 8, used by 0
