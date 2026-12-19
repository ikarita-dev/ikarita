---
type: Part
title: "folder gems/accounts/app/services"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `gems/accounts`](../../gems-accounts.md) › [folder `gems/accounts/app`](../app.md) › folder `gems/accounts/app/services`

# folder `gems/accounts/app/services`

- Kind: folder
- Code: [`gems/accounts/app/services/accounts/magic_link.rb`](../../../../../gems/accounts/app/services/accounts/magic_link.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails app `app-host`](../../app~2dhost.md) · approximate · 1 relation of a part inside · [`app-host/app/controllers/sessions_controller.rb:4`](../../../../../app-host/app/controllers/sessions_controller.rb#L4)
- [Rails controllers `gems/accounts/app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`gems/accounts/app/controllers/accounts/sessions_controller.rb:5`](../../../../../gems/accounts/app/controllers/accounts/sessions_controller.rb#L5)

## Neighbours

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website"):::outside
  ruby_app__gems_accounts__app__controllers["Rails controllers controllers"]
  ruby_app__gems_accounts__app__services["folder services"]:::this
  ruby_app__app_T2dhost -.-> ruby_app__gems_accounts__app__services
  ruby_app__gems_accounts__app__controllers -.-> ruby_app__gems_accounts__app__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website"):::outside
  ruby_app__gems_accounts__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app__gems_accounts__app__services ["folder services"]
    ruby_app__gems_accounts__app__services__accounts["folder accounts"]
  end
  ruby_app__app_T2dhost -.-> ruby_app__gems_accounts__app__services__accounts
  ruby_app__gems_accounts__app__controllers -.-> ruby_app__gems_accounts__app__services__accounts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `gems/accounts/app/services/accounts`](services/accounts.md) · No description in the code. · uses 0, used by 2
