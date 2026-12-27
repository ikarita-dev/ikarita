---
type: Part
title: "module ikarita-git::error"
description: "Says why a call of git gave no result, with the first line of its message."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::error`

# module `ikarita-git::error`

- Kind: module
- Code: [`crates/git/src/error.rs`](../../../../crates/git/src/error.rs)

## What it does

The description file:

> Says why a call of git gave no result, with the first line of its message.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 1e28fab. The code changed after this text.

The doc comment:

> Why a call of git gave no result.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line · [`crates/git/src/error.rs:6`](../../../../crates/git/src/error.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_git__error["module error"]:::this
  crate__ikarita_git__error -.-> crate__ikarita_exec
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
