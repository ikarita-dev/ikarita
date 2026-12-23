---
type: Part
title: "command-line program apps/tool"
description: "Prints the words."
x-ikarita-format: "1"
---

[Map](../README.md) › command-line program `apps/tool`

# command-line program `apps/tool`

- Kind: command-line program
- Code: [`apps/tool/package.json`](../../../apps/tool/package.json)

## What it does

The `description` in `package.json`: Prints the words.

The doc comment:

> Prints each word.

## Entry points and pages

None.

## Uses

- [content folder `apps/tool/words`](../data-store/content-folder-apps~2ftool~2fwords.md) · approximate · reads `apps/tool/words`, 1 relation of a part inside · [`apps/tool/cli.ts:4`](../../../apps/tool/cli.ts#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2ftool_T2fwords[("content folder apps/tool/words")]
  js_app__apps_tool("command-line program apps/tool"):::this
  js_app__apps_tool -.-> data_store__content_folder_apps_T2ftool_T2fwords
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2ftool_T2fwords[("content folder apps/tool/words")]:::outside
  subgraph js_app__apps_tool ["command-line program apps/tool"]
    js_app__apps_tool__cli_T2ets["TypeScript file cli.ts"]
  end
  js_app__apps_tool__cli_T2ets -.-> data_store__content_folder_apps_T2ftool_T2fwords
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/tool/cli.ts`](apps-tool/cli~2ets.md) · Prints each word. · uses 1, used by 0
