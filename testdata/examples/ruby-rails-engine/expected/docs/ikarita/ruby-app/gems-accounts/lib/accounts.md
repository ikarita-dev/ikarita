---
type: Part
title: "folder gems/accounts/lib/accounts"
description: "Sign-in by a magic link."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `gems/accounts`](../../gems-accounts.md) › [folder `gems/accounts/lib`](../lib.md) › folder `gems/accounts/lib/accounts`

# folder `gems/accounts/lib/accounts`

- Kind: folder
- Code: [`gems/accounts/lib/accounts/engine.rb`](../../../../../gems/accounts/lib/accounts/engine.rb)

## What it does

> Sign-in by a magic link.

## Entry points and pages

None.

## Uses

- [Ruby file `gems/accounts/lib/accounts.rb`](accounts~2erb.md) · approximate · 1 relation of a part inside · [`gems/accounts/lib/accounts/engine.rb:4`](../../../../../gems/accounts/lib/accounts/engine.rb#L4)

## Used by

- [Ruby file `gems/accounts/lib/accounts.rb`](accounts~2erb.md) · exact · 1 relation of a part inside · [`gems/accounts/lib/accounts.rb:1`](../../../../../gems/accounts/lib/accounts.rb#L1)

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_accounts__lib__accounts_T2erb["Ruby file accounts.rb"]
  ruby_app__gems_accounts__lib__accounts["folder accounts"]:::this
  ruby_app__gems_accounts__lib__accounts_T2erb --> ruby_app__gems_accounts__lib__accounts
  ruby_app__gems_accounts__lib__accounts -.-> ruby_app__gems_accounts__lib__accounts_T2erb
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__gems_accounts__lib__accounts_T2erb["Ruby file accounts.rb"]:::outside
  subgraph ruby_app__gems_accounts__lib__accounts ["folder accounts"]
    ruby_app__gems_accounts__lib__accounts__engine_T2erb["Ruby file engine.rb"]
  end
  ruby_app__gems_accounts__lib__accounts_T2erb --> ruby_app__gems_accounts__lib__accounts__engine_T2erb
  ruby_app__gems_accounts__lib__accounts__engine_T2erb -.-> ruby_app__gems_accounts__lib__accounts_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `gems/accounts/lib/accounts/engine.rb`](accounts/engine~2erb.md) · Mounts the accounts in a Rails app. · uses 1, used by 1
