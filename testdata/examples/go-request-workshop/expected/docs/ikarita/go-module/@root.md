---
type: Part
title: "Go module example.com/workshop"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/workshop`

# Go module `example.com/workshop`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /static/*` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/main.go:44`](../../../cmd/desk/main.go#L44)
- REST `DELETE /…/kiosk/bookings/:id` · [Go package `cmd/kiosk`](@root/cmd-kiosk.md) · [`cmd/kiosk/main.go:31`](../../../cmd/kiosk/main.go#L31)
- REST `GET /` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/main.go:34`](../../../cmd/desk/main.go#L34)
- REST `GET /admin` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/admin.go:20`](../../../cmd/desk/admin.go#L20)
- REST `GET /admin/export/{table}` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/admin.go:21`](../../../cmd/desk/admin.go#L21)
- REST `GET /api/news` · [Go package `cmd/board`](@root/cmd-board.md) · [`cmd/board/main.go:16`](../../../cmd/board/main.go#L16)
- REST `GET /board/today` · [Go package `cmd/board`](@root/cmd-board.md) · [`cmd/board/main.go:22`](../../../cmd/board/main.go#L22)
- REST `GET /loans/members/{id}` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/tools.go:47`](../../../cmd/desk/tools.go#L47)
- REST `GET /status/open` · [Go package `cmd/status`](@root/cmd-status.md) · [`cmd/status/main.go:27`](../../../cmd/status/main.go#L27)
- REST `GET /tools` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/main.go:37`](../../../cmd/desk/main.go#L37)
- REST `GET /…/kiosk/bookings` · [Go package `cmd/kiosk`](@root/cmd-kiosk.md) · [`cmd/kiosk/main.go:29`](../../../cmd/kiosk/main.go#L29)
- REST `GET /…/kiosk/lamps` · [Go package `cmd/kiosk`](@root/cmd-kiosk.md) · [`cmd/kiosk/main.go:32`](../../../cmd/kiosk/main.go#L32)
- REST `HEAD /api/news` · [Go package `cmd/board`](@root/cmd-board.md) · [`cmd/board/main.go:16`](../../../cmd/board/main.go#L16)
- REST `POST /loans` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/main.go:40`](../../../cmd/desk/main.go#L40)
- REST `POST /status/bell` · [Go package `cmd/status`](@root/cmd-status.md) · [`cmd/status/main.go:27`](../../../cmd/status/main.go#L27)
- REST `POST /tools/{id}` · [Go package `cmd/desk`](@root/cmd-desk.md) · [`cmd/desk/main.go:38`](../../../cmd/desk/main.go#L38)
- REST `POST /…/kiosk/bookings` · [Go package `cmd/kiosk`](@root/cmd-kiosk.md) · [`cmd/kiosk/main.go:30`](../../../cmd/kiosk/main.go#L30)
- REST `PUT /api/news/{id}` · [Go package `cmd/board`](@root/cmd-board.md) · [`cmd/board/main.go:17`](../../../cmd/board/main.go#L17)

## Uses

None.

## Used by

None.

## Addresses to check

- `cmd/desk/admin.go`: `/admin`, `/admin/export/{table}`
- `cmd/desk/tools.go`: `/loans`, `/loans/members/{id}`, `/tools`, `/tools/{id}`
- `internal/store/db.go`: `/admin/export/{table}`, `/tools/{id}`
- `internal/views/frame.templ`: `/loans/members/{id}`
- `internal/views/member.templ`: `/loans/members/{id}`
- `web/templates/head.html`: `/tools`, `/…/kiosk/bookings`
- `web/templates/missing.html`: `/`
- `web/templates/tools.html`: `/tools`, `/…/kiosk/bookings`

## Neighbours

None.

## Inside

This part has 14 parts inside, 0 related parts outside and 12 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `cmd/board`](@root/cmd-board.md) · binary · The board shows the news of the workshop on two old servers. · uses 1, used by 0
- [Go package `cmd/desk`](@root/cmd-desk.md) · binary · The desk is the website of the workshop. · uses 6, used by 0
- [Go package `cmd/kiosk`](@root/cmd-kiosk.md) · binary · The kiosk takes the bookings of the workshop. · uses 1, used by 0
- [Go package `cmd/status`](@root/cmd-status.md) · binary · The status server says if the workshop is open. · uses 2, used by 0
- [Go package `internal/notify/mocknotify`](@root/internal-notify-mocknotify.md) · library · Package mocknotify has a sender for the tests. · uses 0, used by 0

### Row 2

- [Go package `internal/stock`](@root/internal-stock.md) · library · Package stock says which tools a member can take. · uses 2, used by 1

### Row 3

- [Go package `internal/clock`](@root/internal-clock.md) · library · Package clock gives the day in the time zone of the workshop. · uses 0, used by 3
- [Go package `internal/models`](@root/internal-models.md) · library · Package models has the tables of the kiosk. · uses 0, used by 1
- [Go package `internal/notify`](@root/internal-notify.md) · library · Package notify tells a member about a loan. · uses 0, used by 2
- [Go package `internal/pages`](@root/internal-pages.md) · library · Package pages shows the templates of the workshop. · uses 0, used by 1
- [Go package `internal/paths`](@root/internal-paths.md) · library · Package paths has the addresses that more than one page uses. · uses 0, used by 1
- [Go package `internal/store`](@root/internal-store.md) · library · Package store reads and writes the tables of the workshop. · uses 0, used by 1

### Row 4

- [Go package `internal/views`](@root/internal-views.md) · library · Package views has the pages that templ makes. · uses 0, used by 1
- [static folder `web/static`](@root/static.md) · Static folder: files `1 .css, 1 .js`. · uses 0, used by 1
