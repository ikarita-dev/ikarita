---
type: Part
title: "Ruby file gems/members/app/controllers/members/voices_controller.rb"
description: "The voices of the choir."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails engine `gems/members`](../../../../gems-members.md) › [folder `gems/members/app`](../../../app.md) › [Rails controllers `gems/members/app/controllers`](../../controllers.md) › [folder `gems/members/app/controllers/members`](../members.md) › Ruby file `gems/members/app/controllers/members/voices_controller.rb`

# Ruby file `gems/members/app/controllers/members/voices_controller.rb`

- Kind: Ruby file
- Code: [`gems/members/app/controllers/members/voices_controller.rb`](../../../../../../../gems/members/app/controllers/members/voices_controller.rb)

## What it does

> The voices of the choir.

## Entry points and pages

- REST `GET /voices` · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../../../../../gems/members/app/controllers/members/voices_controller.rb#L4)
- Page `members/voices/index.html.erb` · [`gems/members/app/views/members/voices/index.html.erb`](../../../../../../../gems/members/app/views/members/voices/index.html.erb)

## Uses

- [templates `gems/members/app/views`](../../views.md) · exact · 1 relation of a part inside · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../../../../../gems/members/app/controllers/members/voices_controller.rb#L4)

## Used by

- [settings `gems/members/config`](../../../config.md) · exact · 1 relation of a part inside · [`gems/members/config/routes.rb:2`](../../../../../../../gems/members/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_members__config["settings config"]:::outside
  ruby_app__gems_members__app__controllers__members__voices_Ucontroller_T2erb["Ruby file voices_controller.rb"]:::this
  ruby_app__gems_members__app__views["templates views"]:::outside
  ruby_app__gems_members__config --> ruby_app__gems_members__app__controllers__members__voices_Ucontroller_T2erb
  ruby_app__gems_members__app__controllers__members__voices_Ucontroller_T2erb --> ruby_app__gems_members__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
