---
type: Part
title: "Ruby file gems/accounts/app/services/accounts/magic_link.rb"
description: "Sends a link that signs a person in."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails engine `gems/accounts`](../../../../gems-accounts.md) › [folder `gems/accounts/app`](../../../app.md) › [folder `gems/accounts/app/services`](../../services.md) › [folder `gems/accounts/app/services/accounts`](../accounts.md) › Ruby file `gems/accounts/app/services/accounts/magic_link.rb`

# Ruby file `gems/accounts/app/services/accounts/magic_link.rb`

- Kind: Ruby file
- Code: [`gems/accounts/app/services/accounts/magic_link.rb`](../../../../../../../gems/accounts/app/services/accounts/magic_link.rb)

## What it does

> Sends a link that signs a person in.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails app `app-host`](../../../../app~2dhost.md) · approximate · 1 relation of a part inside · [`app-host/app/controllers/sessions_controller.rb:4`](../../../../../../../app-host/app/controllers/sessions_controller.rb#L4)
- [Rails controllers `gems/accounts/app/controllers`](../../controllers.md) · approximate · 1 relation of a part inside · [`gems/accounts/app/controllers/accounts/sessions_controller.rb:5`](../../../../../../../gems/accounts/app/controllers/accounts/sessions_controller.rb#L5)

## Neighbours

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website"):::outside
  ruby_app__gems_accounts__app__services__accounts__magic_Ulink_T2erb["Ruby file magic_link.rb"]:::this
  ruby_app__gems_accounts__app__controllers["Rails controllers controllers"]:::outside
  ruby_app__app_T2dhost -.-> ruby_app__gems_accounts__app__services__accounts__magic_Ulink_T2erb
  ruby_app__gems_accounts__app__controllers -.-> ruby_app__gems_accounts__app__services__accounts__magic_Ulink_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
