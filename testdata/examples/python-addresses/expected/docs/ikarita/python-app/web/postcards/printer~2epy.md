---
type: Part
title: "Python file web/postcards/printer.py"
description: "Sends a card to the printer."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `web`](../../web.md) › [folder `web/postcards`](../postcards.md) › Python file `web/postcards/printer.py`

# Python file `web/postcards/printer.py`

- Kind: Python file
- Code: [`web/postcards/printer.py`](../../../../../web/postcards/printer.py)

## What it does

> Sends a card to the printer.

## Entry points and pages

None.

## Uses

- [Python file `web/postcards/settings.py`](settings~2epy.md) · exact · import · [`web/postcards/printer.py:8`](../../../../../web/postcards/printer.py#L8)
- [web address `api.card-printer.dev`](../../../outside-service/web-address-card-printer.dev.md) · approximate · address `api.card-printer.dev` · [`web/postcards/printer.py:10`](../../../../../web/postcards/printer.py#L10)
- [web address `queue.fast-paper.dev`](../../../outside-service/web-address-fast-paper.dev.md) · approximate · address `queue.fast-paper.dev` · [`web/postcards/printer.py:16`](../../../../../web/postcards/printer.py#L16)
- [web address `slow-mail.dev`](../../../outside-service/web-address-slow-mail.dev.md) · approximate · address `slow-mail.dev` · [`web/postcards/printer.py:32`](../../../../../web/postcards/printer.py#L32)
- [web address `api.stamps-of-the-world.dev`](../../../outside-service/web-address-stamps-of-the-world.dev.md) · approximate · address `api.stamps-of-the-world.dev` · [`web/postcards/printer.py:30`](../../../../../web/postcards/printer.py#L30)

## Used by

- [Python file `web/postcards/main.py`](main~2epy.md) · exact · import · [`web/postcards/main.py:8`](../../../../../web/postcards/main.py#L8)

## Addresses to check

- `/cards`

## Neighbours

```mermaid
flowchart TB
  python_app__web__postcards__main_T2epy["Python file main.py"]
  python_app__web__postcards__printer_T2epy["Python file printer.py"]:::this
  python_app__web__postcards__settings_T2epy["Python file settings.py"]
  outside_service__web_address_card_printer_Ddev[/"web address api.card-printer.dev"/]:::outside
  outside_service__web_address_fast_paper_Ddev[/"web address queue.fast-paper.dev"/]:::outside
  outside_service__web_address_slow_mail_Ddev[/"web address slow-mail.dev"/]:::outside
  outside_service__web_address_stamps_of_the_world_Ddev[/"web address api.stamps-of-the-world.dev"/]:::outside
  python_app__web__postcards__main_T2epy --> python_app__web__postcards__printer_T2epy
  python_app__web__postcards__printer_T2epy --> python_app__web__postcards__settings_T2epy
  python_app__web__postcards__printer_T2epy -.-> outside_service__web_address_card_printer_Ddev
  python_app__web__postcards__printer_T2epy -.-> outside_service__web_address_fast_paper_Ddev
  python_app__web__postcards__printer_T2epy -.-> outside_service__web_address_slow_mail_Ddev
  python_app__web__postcards__printer_T2epy -.-> outside_service__web_address_stamps_of_the_world_Ddev
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
