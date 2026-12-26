---
type: Part
title: "static folder app/assets"
description: "Static folder: files `1 .css`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › static folder `app/assets`

# static folder `app/assets`

- Kind: static folder
- Code: [`app/assets/`](../../../../../app/assets/)

## What it does

- Files: `1 .css`
- Folders: `stylesheets`
- Served at: `/assets`

## Entry points and pages

None.

## Uses

None.

## Used by

- [templates `app/views`](views.md) · exact · 1 relation of a part inside · [`app/views/layouts/application.html.erb:9`](../../../../../app/views/layouts/application.html.erb#L9)

Indirect: 5 more parts, through the parts above.

## Addresses to check

- `stylesheets/application.css`: More than 16 routes

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__assets["static folder assets"]:::this
  ruby_app___Aroot__app__views["templates views"]
  ruby_app___Aroot__app__views --> ruby_app___Aroot__app__assets
  classDef this stroke-width:3px
```
