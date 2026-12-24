---
type: Part
title: "Python file web/postcards/main.py"
description: "Starts the app."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `web`](../../web.md) › [folder `web/postcards`](../postcards.md) › Python file `web/postcards/main.py`

# Python file `web/postcards/main.py`

- Kind: Python file
- Code: [`web/postcards/main.py`](../../../../../web/postcards/main.py)

## What it does

> Starts the app.
>
> The manual of the printer is at https://manual.printer-docs.dev.

## Entry points and pages

- REST `POST /cards` · [`web/postcards/main.py:14`](../../../../../web/postcards/main.py#L14)

## Uses

- [Python file `web/postcards/pictures.py`](pictures~2epy.md) · exact · import · [`web/postcards/main.py:8`](../../../../../web/postcards/main.py#L8)
- [Python file `web/postcards/printer.py`](printer~2epy.md) · exact · import · [`web/postcards/main.py:8`](../../../../../web/postcards/main.py#L8)

Indirect: 9 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app__web__postcards__main_T2epy["Python file main.py"]:::this
  python_app__web__postcards__pictures_T2epy["Python file pictures.py"]
  python_app__web__postcards__printer_T2epy["Python file printer.py"]
  python_app__web__postcards__main_T2epy --> python_app__web__postcards__pictures_T2epy
  python_app__web__postcards__main_T2epy --> python_app__web__postcards__printer_T2epy
  classDef this stroke-width:3px
```
