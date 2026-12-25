---
type: Part
title: "Ruby file app/controllers/comments_controller.rb"
description: "Keeps the comments on a member of the staff."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/comments_controller.rb`

# Ruby file `app/controllers/comments_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/comments_controller.rb`](../../../../../../app/controllers/comments_controller.rb)
- Base class: `ApplicationController`

## What it does

> Keeps the comments on a member of the staff.

## Entry points and pages

- REST `GET /staff/:staff_id/comments` · [`app/controllers/comments_controller.rb:3`](../../../../../../app/controllers/comments_controller.rb#L3)
- REST `POST /staff/:staff_id/comments` · [`app/controllers/comments_controller.rb:5`](../../../../../../app/controllers/comments_controller.rb#L5)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:9`](../../../../../../config/routes.rb#L9)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__comments_Ucontroller_T2erb["Ruby file comments_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__comments_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
