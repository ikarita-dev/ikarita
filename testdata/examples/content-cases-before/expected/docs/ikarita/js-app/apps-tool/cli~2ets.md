---
type: Part
title: "TypeScript file apps/tool/cli.ts"
description: "Prints each word."
x-ikarita-format: "1"
---

[Map](../../README.md) › [command-line program `apps/tool`](../apps-tool.md) › TypeScript file `apps/tool/cli.ts`

# TypeScript file `apps/tool/cli.ts`

- Kind: TypeScript file
- Code: [`apps/tool/cli.ts`](../../../../apps/tool/cli.ts)

## What it does

> Prints each word.

## Entry points and pages

None.

## Uses

- [content folder `apps/tool/words`](../../data-store/content-folder-apps~2ftool~2fwords.md) · approximate · reads `apps/tool/words` · [`apps/tool/cli.ts:4`](../../../../apps/tool/cli.ts#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2ftool_T2fwords[("content folder apps/tool/words")]:::outside
  js_app__apps_tool__cli_T2ets["TypeScript file cli.ts"]:::this
  js_app__apps_tool__cli_T2ets -.-> data_store__content_folder_apps_T2ftool_T2fwords
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
