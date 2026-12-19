---
type: Part
title: "Rails controllers app-host/app/controllers"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `app-host`](../../app~2dhost.md) › [folder `app-host/app`](../app.md) › Rails controllers `app-host/app/controllers`

# Rails controllers `app-host/app/controllers`

- Kind: Rails controllers
- Code: [`app-host/app/controllers/sessions_controller.rb`](../../../../../app-host/app/controllers/sessions_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails engine `gems/accounts`](../../gems-accounts.md) · approximate · 1 relation of a part inside · [`app-host/app/controllers/sessions_controller.rb:4`](../../../../../app-host/app/controllers/sessions_controller.rb#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_accounts("Rails engine gems/accounts · library"):::outside
  ruby_app__app_T2dhost__app__controllers["Rails controllers controllers"]:::this
  ruby_app__app_T2dhost__app__controllers -.-> ruby_app__gems_accounts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__gems_accounts("Rails engine gems/accounts · library"):::outside
  subgraph ruby_app__app_T2dhost__app__controllers ["Rails controllers controllers"]
    ruby_app__app_T2dhost__app__controllers__sessions_Ucontroller_T2erb["Ruby file sessions_controller.rb"]
  end
  ruby_app__app_T2dhost__app__controllers__sessions_Ucontroller_T2erb -.-> ruby_app__gems_accounts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app-host/app/controllers/sessions_controller.rb`](controllers/sessions_controller~2erb.md) · Signs a person in with a magic link. · uses 1, used by 0
