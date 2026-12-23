---
type: Part
title: "content folder apps/tool/words"
description: "Content folder: files `1 .txt`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `apps/tool/words`

# content folder `apps/tool/words`

- Kind: content folder
- Code: [`apps/tool/words/`](../../../apps/tool/words/)

## Used for

`tool ›`

- [TypeScript file `apps/tool/cli.ts`](../js-app/apps-tool/cli~2ets.md): Prints each word. Reads `apps/tool/words`.

## What it does

- Files: `1 .txt`

## Uses

None.

## Used by

- [command-line program `apps/tool`](../js-app/apps-tool.md) · approximate · reads `apps/tool/words`, 1 relation of a part inside · [`apps/tool/cli.ts:4`](../../../apps/tool/cli.ts#L4)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2ftool_T2fwords[("content folder apps/tool/words")]:::this
  js_app__apps_tool("command-line program apps/tool")
  js_app__apps_tool -.-> data_store__content_folder_apps_T2ftool_T2fwords
  classDef this stroke-width:3px
```
