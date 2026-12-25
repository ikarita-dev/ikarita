---
type: Part
title: "Rails controllers gems/members/app/controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `gems/members`](../../gems-members.md) › [folder `gems/members/app`](../app.md) › Rails controllers `gems/members/app/controllers`

# Rails controllers `gems/members/app/controllers`

- Kind: Rails controllers
- Code: [`gems/members/app/controllers/members/voices_controller.rb`](../../../../../gems/members/app/controllers/members/voices_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /voices` · [Ruby file `gems/members/app/controllers/members/voices_controller.rb`](controllers/members/voices_controller~2erb.md) · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../../../gems/members/app/controllers/members/voices_controller.rb#L4)
- Page `members/voices/index.html.erb` · [Ruby file `gems/members/app/controllers/members/voices_controller.rb`](controllers/members/voices_controller~2erb.md) · [`gems/members/app/views/members/voices/index.html.erb`](../../../../../gems/members/app/views/members/voices/index.html.erb)

## Uses

- [templates `gems/members/app/views`](views.md) · exact · 1 relation of a part inside · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../../../gems/members/app/controllers/members/voices_controller.rb#L4)

## Used by

- [settings `gems/members/config`](../config.md) · exact · 1 relation of a part inside · [`gems/members/config/routes.rb:2`](../../../../../gems/members/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_members__config["settings config"]:::outside
  ruby_app__gems_members__app__controllers["Rails controllers controllers"]:::this
  ruby_app__gems_members__app__views["templates views"]
  ruby_app__gems_members__config --> ruby_app__gems_members__app__controllers
  ruby_app__gems_members__app__controllers --> ruby_app__gems_members__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__gems_members__config["settings config"]:::outside
  ruby_app__gems_members__app__views["templates views"]:::outside
  subgraph ruby_app__gems_members__app__controllers ["Rails controllers controllers"]
    ruby_app__gems_members__app__controllers__members["folder members"]
  end
  ruby_app__gems_members__config --> ruby_app__gems_members__app__controllers__members
  ruby_app__gems_members__app__controllers__members --> ruby_app__gems_members__app__views
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `gems/members/app/controllers/members`](controllers/members.md) · No description yet. · uses 1, used by 1
