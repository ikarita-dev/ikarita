---
type: Part
title: "folder web/postcards"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `web`](../web.md) › folder `web/postcards`

# folder `web/postcards`

- Kind: folder
- Code: [`web/postcards/__init__.py`](../../../../web/postcards/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `POST /cards` · [Python file `web/postcards/main.py`](postcards/main~2epy.md) · [`web/postcards/main.py:14`](../../../../web/postcards/main.py#L14)

## Uses

- [Flask app `cropper`](../cropper.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:10`](../../../../web/postcards/pictures.py#L10)
- [AI service `OpenAI`](../../outside-service/service-openai.md) · exact · 1 relation of a part inside · [`web/postcards/pictures.py:3`](../../../../web/postcards/pictures.py#L3)
- [chat service `Telegram`](../../outside-service/service-telegram.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:9`](../../../../web/postcards/pictures.py#L9)
- [web address `api.card-printer.dev`](../../outside-service/web-address-card-printer.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:10`](../../../../web/postcards/printer.py#L10)
- [web address `queue.fast-paper.dev`](../../outside-service/web-address-fast-paper.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:16`](../../../../web/postcards/printer.py#L16)
- [web address `slow-mail.dev`](../../outside-service/web-address-slow-mail.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:32`](../../../../web/postcards/printer.py#L32)
- [web address `models.small-lab.dev`](../../outside-service/web-address-small-lab.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:5`](../../../../web/postcards/pictures.py#L5)
- [web address `api.stamps-of-the-world.dev`](../../outside-service/web-address-stamps-of-the-world.dev.md) · approximate · 1 relation of a part inside · [`web/postcards/printer.py:30`](../../../../web/postcards/printer.py#L30)

## Used by

None.

## Addresses to check

- `main.py`: `/cards`
- `pictures.py`: `/cards`
- `printer.py`: `/cards`

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 8 related parts outside and 11 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `web/postcards/main.py`](postcards/main~2epy.md) · Starts the app. · uses 2, used by 0

### Row 2

- [Python file `web/postcards/pictures.py`](postcards/pictures~2epy.md) · Asks a model of another company to crop a picture. · uses 4, used by 1
- [Python file `web/postcards/printer.py`](postcards/printer~2epy.md) · Sends a card to the printer. · uses 5, used by 1
- [Python file `web/postcards/settings.py`](postcards/settings~2epy.md) · The settings of the app. · uses 0, used by 1
