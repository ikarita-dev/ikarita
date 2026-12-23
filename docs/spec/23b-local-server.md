---
type: Spec
title: "ikarita spec — the local server of open and template, its safety, the size and the tests"
description: "How ikarita open and ikarita template serve the page from 127.0.0.1 in a terminal, so that Save writes ikarita.toml and the card shows the top of a file: the port, the key, the requests, what stays one file, the Share button through the server, what the page does when the server stops, the size within 180 000 bytes, and the tests. The second of two files on 0.1.0-alpha.10."
tags: [ikarita, spec, alpha-10]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-19T06:48:19+09:00" }
---

This file is the second of two files on `0.1.0-alpha.10`.
[23a](/spec/23a-description-templates.md) says what the person sees. This
file says how the page talks to the tool. The rows D346 to D360 and D391 to D395 are in [the decisions](/decisions.md).

# When the page is served

**(D347; it changes D61 for one case)**

| Command | How the page comes | Save |
| --- | --- | --- |
| `ikarita open` in a terminal | the local server | yes |
| `ikarita template` in a terminal | the local server, on the template view | yes |
| `ikarita open` with no terminal, or with `--json` | one file in the cache folder, as today | no |
| `ikarita open --out <file>` | one file, as today (D61) | no |
| a shared map | the share service | no |

- "In a terminal" means that stdin and stdout are terminals. Reason: an
  agent or a script that runs `ikarita open` must not wait forever. The
  skill says `open` is for a person (it says so today).
- **The page plus the template view** (D391; it changes D347): the
  server sends the same complete page (mode `local`, with the flag
  `served`), with two more tags that load the template view from the
  server: `<link rel="stylesheet" href="/template.css">` and `<script
  src="/template.js"></script>`. The map, the card and the views are in
  the page as before; only the template view, which works only with the
  server, comes in two files. The page loads them with the page: the
  content policy has `require-trusted-types-for 'script'`, so the page
  cannot add a script tag at the first click.
- A page with no server has no template view and no button for it
  (D392; [23a](/spec/23a-description-templates.md)).
- `open` in a terminal still records the look (D138), prints its lines
  ([23a](/spec/23a-description-templates.md)) and then waits.

# The server

**(D348)**

- **Only the standard library of Rust**: `std::net::TcpListener`, one
  small HTTP/1.1 reader with `Content-Length`, `Connection: close`, no
  keep-alive, one request on each
  connection and one thread for each connection (Safari opens a connection
  before it needs one; on one thread, the page then waited 10 seconds). No new dependency
  (16d). The surface is four routes; a library would add more code than it
  saves.
- **Address**: `127.0.0.1` only (never `0.0.0.0`, never `::`).
- **Port**: 4317. When it is busy, 4318 to 4326, then a port that the
  system gives. The printed address is the real one. The theme of the
  page is kept by the origin, so the fixed first port keeps it between
  runs.
- **No lock.** Two servers (two terminals, the same or two repositories)
  each take their own port. A Save writes the file safely (below), so the
  last Save wins; the other page does not know it until it loads again.
  Reason: a lock adds a stale-lock case and gives the person nothing.
- **It stops** with Ctrl+C (SIGINT), SIGTERM, or when the terminal closes
  (SIGHUP). It prints nothing more and exits 0. No idle stop: the person
  started it and sees it in the terminal.

## The routes

| Route | Answer |
| --- | --- |
| `GET /` | the page (`text/html; charset=utf-8`, `Cache-Control: no-store`) |
| `GET /template.js` | the script of the template view (`text/javascript; charset=utf-8`), public |
| `GET /template.css` | the style of the template view (`text/css; charset=utf-8`), public |
| `GET /top/<stable name>` | the top of the file of that part (below), as JSON |
| `POST /template` | writes `ikarita.toml`; the body is `{ "template": "doc" }` or with `"custom": "<text>"` |
| `POST /share` | the Share button through the server (below) |
| each other | 404, with no body |

## Safety

**(D348)** Each rule has a test.

1. **Host**: each request must have `Host: 127.0.0.1:<port>`, else 421.
   This stops a site that points its own name at `127.0.0.1` (DNS
   rebinding).
2. **Key**: the server makes a random key of 32 bytes (OS random) at its
   start and writes it in the page. Each request but `GET /` and the two
   files of the template view (they hold no data) must send it
   in the header `X-Ikarita-Key`, else 403. A page of another origin
   cannot read our page, and a custom header from another origin needs a
   preflight, which the server refuses (`OPTIONS` gives 405, with no
   `Access-Control-*` header).
3. **Origin**: a `POST` or `DELETE` with an `Origin` header must have
   `http://127.0.0.1:<port>`, else 403.
4. **Limits**: a request head of at most 8 KiB, a body of at most 4 KiB
   (Save) or 2 MiB (Share, D142), 10 seconds to read a request; else the
   connection closes.
5. **No path from the request**: `/top/<stable name>` gives only the file
   of a part that the snapshot of this server has; a name that it does
   not have gives 404. The server never opens a path that the request
   gives.
6. **The write**: `ikarita.toml` is written to a temporary file in the
   root and renamed over the old file. The server checks the template
   with the same rules as the command (`settings-bad` gives 400 with the
   message). It changes only the keys of `[descriptions]` (23a).
7. The answers have `X-Content-Type-Options: nosniff`, `Referrer-Policy:
   no-referrer` and a `Content-Security-Policy`. The policy of the page
   allows its inline style and script by hash, `'self'` for the style
   and the script of the template view, `img-src data:` for its empty
   icon (so a browser asks no icon of the server), and `connect-src
   'self'`.

# The top of a file

**(D350)** The page never holds the text of the code: a shared
map must not carry code. When the card shows a preview, the page asks the
server for `GET /top/<stable name>`. The answer has the path, the first
12 lines of the file (each cut at 200 characters) and the line of the
first import. The server reads the file of the working folder at that
time. A file that is not text gives an empty list.

A component file (`0.1.0-alpha.12`, D382,
[25a](/spec/25a-component-files.md)) gets its description inside its
first script block. The answer then has three more fields:

- `above`: the number of first lines of the list before the place of
  the comment (the lines up to the `>` of the start tag of the first
  script block, or the first `---` of Astro); 0 for each other file.
- `from`: the line of the first line of the list. When the start tag is
  below line 6, the list starts at the start tag (`above` is 1), so the
  preview shows the place and not the template; else `from` is 1.
- `form`: `html` for a `.vue` or `.svelte` file with no script block
  (the preview shows `<!-- … -->` on line 1), `fence` for an `.astro`
  file with no `---` block (the preview shows `---`, the comment and
  `---`); else null.

The page draws `…` when `from` is over 1, the lines of `above`, the added
lines, then the rest.

# Share through the server

**(D349)** The share service accepts the page of `open` only
from the origin `null` (a page from a file). A page from
`http://127.0.0.1:<port>` has another origin, so the Share button would
fail. So, in a served page, the Share button sends the locked data to
the server (`POST /share`), and the server sends it to the share service
(the address of `--service`, D192), as `ikarita share` does, and gives
back the answer. The lock stays in the page; the server sees only locked
bytes. The share service does not change, so a company with its own
share service (D143) needs no update. `open` uses the network only when
the person clicks Share, as before (D84).

The other way (the share service also accepts `http://127.0.0.1:*`)
needs a deploy of the service and an update of each company copy.

# When the server stops

The page in the browser stays complete: the map, the card and the views
work. Only the calls to the server fail: Save says `The map server
stopped. Run ikarita template again to save.` and stays, the preview
shows the added lines only, and Share says `The map server stopped. Run
ikarita open again to share.` When another server answers on the port,
Save says `The map server started again. Reload the page to save.`
After a Save, the server puts the saved template in the page that it
serves, so a reload shows it (D394).

# The size

**(D360, D391)** The style and the script stay at most 180 000 bytes
in each delivery (D336), with no minification. Free before the work:
7 241 bytes (`local` 172 759). The first slice put the template view in
the `local` delivery and took it to 180 040 bytes; so the template view
is in no delivery (D391). It has at most 24 000 bytes, style and script
together, with no minification, and a test checks it. Each delivery
gets only the small hooks and the words of "Before" and "After". At the
end of the build: `local` 174 892, `file` 162 061, `shared` 170 942, the
template view 16 141. The data and the HTML of
`example-fleet` stay at most 285 000 bytes (D338; 1 402 free): the new
snapshot fields must fit.

# The tests

- **Rust, server**: each rule of "Safety" (Host, key, origin, `OPTIONS`,
  the limits, an unknown stable name, the write by rename), the port
  steps when 4317 is busy, the stop.
- **Rust, settings**: read, write with the other lines kept, the custom
  rules, a bad value, an unknown key.
- **Rust, readers and core**: the comment after the imports, `export …
  from`, the custom template removed from the text, the proposed part
  (barrel left out, tie, no part), the last line of `map` with the raise.
- **Freshness tests**: the lines of `map`, the hook and `check` before and
  after a template, `IKARITA_DESCRIPTIONS=warn` after a template, the
  block of `AGENTS.md` in each state, an alpha.9 job file at the raise.
- **Browser tests**: the view from the bottom bar, the card button and
  `?template`, each pick and the preview, Custom with a bad text, Save
  against the server, the server stopped, the page with no server, the
  colours after a template, the chip, 390, 1440, 1920 and 2560 px, ink and
  paper.
- **The command**: `ikarita template doc`, `custom --text`, `--json`, and
  with no terminal.

# The order of work

1. Settings file, the command with a name, the reader rules, the words
   of the terminal, the hook, CI, AGENTS.md, the skill, the last line.
2. The server, `open` and `template` in a terminal, Share through it.
3. The page: the view, the preview, before and after. Measure the size
   after its first slice.
4. The test run on scratchpad copies of the owner's projects, with
   pictures, before the merge.

# Related

- [Description templates](/spec/23a-description-templates.md)
- [The commands: open and the skill](/spec/10c-commands-open-skill.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [The share service: safety](/spec/14f-share-service-safety.md)
- [The interactive page: grounds and tests](/spec/12g-page-grounds-tests.md)
