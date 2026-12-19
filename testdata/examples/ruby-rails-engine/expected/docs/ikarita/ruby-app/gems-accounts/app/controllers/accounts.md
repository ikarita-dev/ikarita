---
type: Part
title: "folder gems/accounts/app/controllers/accounts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails engine `gems/accounts`](../../../gems-accounts.md) › [folder `gems/accounts/app`](../../app.md) › [Rails controllers `gems/accounts/app/controllers`](../controllers.md) › folder `gems/accounts/app/controllers/accounts`

# folder `gems/accounts/app/controllers/accounts`

- Kind: folder
- Code: [`gems/accounts/app/controllers/accounts/sessions_controller.rb`](../../../../../../gems/accounts/app/controllers/accounts/sessions_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `gems/accounts/app/services`](../services.md) · approximate · 1 relation of a part inside · [`gems/accounts/app/controllers/accounts/sessions_controller.rb:5`](../../../../../../gems/accounts/app/controllers/accounts/sessions_controller.rb#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_accounts__app__controllers__accounts["folder accounts"]:::this
  ruby_app__gems_accounts__app__services["folder services"]:::outside
  ruby_app__gems_accounts__app__controllers__accounts -.-> ruby_app__gems_accounts__app__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__gems_accounts__app__services["folder services"]:::outside
  subgraph ruby_app__gems_accounts__app__controllers__accounts ["folder accounts"]
    ruby_app__gems_accounts__app__controllers__accounts__sessions_Ucontroller_T2erb["Ruby file sessions_controller.rb"]
  end
  ruby_app__gems_accounts__app__controllers__accounts__sessions_Ucontroller_T2erb -.-> ruby_app__gems_accounts__app__services
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `gems/accounts/app/controllers/accounts/sessions_controller.rb`](accounts/sessions_controller~2erb.md) · The sign-in pages of the engine. · uses 1, used by 0
