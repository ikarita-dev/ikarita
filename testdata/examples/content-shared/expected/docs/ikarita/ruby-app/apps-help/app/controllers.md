---
type: Part
title: "Rails controllers apps/help/app/controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `apps/help`](../../apps-help.md) › [folder `apps/help/app`](../app.md) › Rails controllers `apps/help/app/controllers`

# Rails controllers `apps/help/app/controllers`

- Kind: Rails controllers
- Code: [`apps/help/app/controllers/faqs_controller.rb`](../../../../../apps/help/app/controllers/faqs_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /faqs` · [Ruby file `apps/help/app/controllers/faqs_controller.rb`](controllers/faqs_controller~2erb.md) · [`apps/help/app/controllers/faqs_controller.rb:3`](../../../../../apps/help/app/controllers/faqs_controller.rb#L3)

## Uses

- [Rails models `apps/help/app/models`](models.md) · approximate · 1 relation of a part inside · [`apps/help/app/controllers/faqs_controller.rb:4`](../../../../../apps/help/app/controllers/faqs_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [settings `apps/help/config`](../config.md) · exact · 1 relation of a part inside · [`apps/help/config/routes.rb:2`](../../../../../apps/help/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__apps_help__config["settings config"]:::outside
  ruby_app__apps_help__app__controllers["Rails controllers controllers"]:::this
  ruby_app__apps_help__app__models["Rails models models"]
  ruby_app__apps_help__config --> ruby_app__apps_help__app__controllers
  ruby_app__apps_help__app__controllers -.-> ruby_app__apps_help__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__apps_help__config["settings config"]:::outside
  ruby_app__apps_help__app__models["Rails models models"]:::outside
  subgraph ruby_app__apps_help__app__controllers ["Rails controllers controllers"]
    ruby_app__apps_help__app__controllers__faqs_Ucontroller_T2erb["Ruby file faqs_controller.rb"]
  end
  ruby_app__apps_help__config --> ruby_app__apps_help__app__controllers__faqs_Ucontroller_T2erb
  ruby_app__apps_help__app__controllers__faqs_Ucontroller_T2erb -.-> ruby_app__apps_help__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `apps/help/app/controllers/faqs_controller.rb`](controllers/faqs_controller~2erb.md) · Shows the questions and their answers. · uses 1, used by 1
