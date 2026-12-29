---
type: Spec
title: "ikarita spec — the local server of open, its safety, the size and the tests"
description: "How ikarita open serves the page from 127.0.0.1 in a terminal, so that a person can edit and commit a description: the port, the key, the requests, what stays one file, the Share button through the server, what the page does when the server stops, the size within 180 000 bytes, and the tests. The second of two files on 0.1.0-alpha.10."
tags: [ikarita, spec, alpha-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T09:45:00+09:00" }
---

This file is the second of two files on `0.1.0-alpha.10`.
[23a](/spec/23a-description-templates.md) says what the person sees. This
file says how the page talks to the tool. The rows D346 to D360 and D391 to D395 are in [the decisions](/decisions.md).

**Changed by `0.1.0-alpha.19`** (D590): there is no template view and no
`ikarita template`. So the routes `POST /template`, `GET /top/<stable
name>`, `GET /template.js` and `GET /template.css` are gone. The server
now saves and commits descriptions ([29c](/spec/29c-description-file-page.md)).
The text below is the state of now; the section "The top of a file" was
removed with its route (D350, D397).

# When the page is served

**(D347; it changes D61 for one case)**

| Command | How the page comes | Save |
| --- | --- | --- |
| `ikarita open` in a terminal | the local server | yes |
| `ikarita open` with no terminal, or with `--json` | the local server, which continues after the command ([23c](/spec/23c-open-for-an-agent.md), D1021); one file when there is no server or no browser | yes; in a file no |
| `ikarita open --out <file>` | one file, as today (D61) | no |
| a shared map | the share service | no |

- "In a terminal" means that stdin and stdout are terminals. Reason: an
  agent or a script that runs `ikarita open` must not wait forever.
- **The page plus the edit part** (D391, D526; it changes D347): the
  server sends the same complete page (mode `local`, with the flag
  `served`), with two more tags that load the edit part from the server:
  `<link rel="stylesheet" href="/edit.css">` and `<script
  src="/edit.js"></script>`. The map, the card and the views are in the
  page as before. The page loads the two files with the page: the content
  policy has `require-trusted-types-for 'script'`, so the page cannot add
  a script tag at the first click. The files `/read.css` and `/read.js`, which
  show the text of a file, have the same rules ([34a](/spec/34a-read-files.md),
  D812).
- A page with no server has no `Edit`.
- `open` in a terminal still records the look (D138), prints its lines
  ([10c](/spec/10c-commands-open-skill.md)) and then waits.

# The server

**(D348)**

- **Only the standard library of Rust**: `std::net::TcpListener`, one
  small HTTP/1.1 reader with `Content-Length`, `Connection: close`, no
  keep-alive, one request on each
  connection and one thread for each connection (Safari opens a connection
  before it needs one; on one thread, the page then waited 10 seconds). No new dependency
  (16d). The surface is a few routes; a library would add more code than it
  saves.
- **Address**: `127.0.0.1` only (never `0.0.0.0`, never `::`).
- **Port**: 4317. When it is busy, 4318 to 4326, then a port that the
  system gives. The printed address is the real one. The theme of the
  page is kept by the origin, so the fixed first port keeps it between
  runs.
- **It answers first** (D1105): the tool answers requests before it starts
  the program of the browser. On a Linux with no desktop, `xdg-open` becomes
  the browser and stays, and the tool waits 5 seconds for it (`10c`): the
  page does not wait for this.
- **No lock.** Two servers (two terminals, the same or two repositories)
  each take their own port. A Save has the revision of the file that
  its page knows, so it never writes over the text of the other page: it
  gets the answer 409 (29c). Reason: a lock adds a stale-lock case and
  gives the person nothing.
- **It stops** with Ctrl+C (SIGINT), SIGTERM, or when the terminal closes
  (SIGHUP). It prints nothing more and exits 0. No idle stop in a terminal:
  the person started it and sees it there. A server with no terminal stops
  by itself (`23c`, D1021).

## The routes

| Route | Answer |
| --- | --- |
| `GET /map/<secret>` | the page (`text/html; charset=utf-8`, `Cache-Control: no-store`); the secret is in the printed address (D1022) |
| `GET /map/<ticket>` | the first time 303 to the address of the page, then 403 (`23c`, D1022) |
| `GET /`, `GET /map/<other text>` | 403, with a short page that has no data |
| `GET /edit.js` | the script of the edit part (`text/javascript; charset=utf-8`), public |
| `GET /phone.css`, `GET /phone.js` | the layout of a narrow screen ([12h](/spec/12h-page-narrow.md)), public; the page asks for them only there |
| `GET /edit.css` | the style of the edit part (`text/css; charset=utf-8`), public |
| `GET /read.js`, `GET /read.css` | the script and the style of the text of a file (34a), public |
| `POST /read` | the text of one file of the list of the map (34a) |
| `GET /why.js`, `GET /why.css` | the script and the style of the list of the changes (36a), public |
| `GET /differs.js`, `GET /differs.css` | the script and the style of what is different for an address, and of the card of a table (36b), public |
| `GET /differs/<commit>` | what each address does now that it did not do before this commit, as JSON; `now` is the work that is not committed. It needs the key (36b, D963) |
| `GET /tables` | where the code makes each table, and the words of its author, as JSON (36b, D965); it needs the key |
| `GET /reasons` | the commits since the compared point with their messages, and the files that are not committed, as JSON (36a, D935); it needs the key |
| `GET /age.js`, `GET /age.css` | the script and the style of the ages of the descriptions (13b), public |
| `GET /age/<part>` | the age of the description of one part of the map, as JSON (13b, D974); it needs the key |
| `GET /ages` | all ages of the map that leaves the computer, for the button Share (13b, D974); it needs the key |
| `POST /description` | writes one entry of a description file (29c, "Save") |
| `POST /commit` | commits one description file (29c, "Commit") |
| `POST /share` | the Share button through the server (below) |
| `GET /here.js` | the script of the questions of the page and of its sign of life (`23c`), public |
| `GET /here` | 204: the page is there (`23c`); it needs the key |
| `POST /ikarita/stop` | 204, and the server stops (`23c`); it needs the key. A server in a terminal answers 404 |
| each other | 404, with no body |

## Safety

**(D348)** Each rule has a test.

1. **Host**: each request must have `Host: 127.0.0.1:<port>`, else 421.
   This stops a site that points its own name at `127.0.0.1` (DNS
   rebinding).
2. **Key**: the server makes a random key of 32 bytes (OS random) at its
   start and writes it in the page. Each request but the one for the page and the
   files of the edit part and of the text of a file (they hold no data) must send it
   in the header `X-Ikarita-Key`, else 403. A page of another origin
   cannot read our page, and a custom header from another origin needs a
   preflight, which the server refuses (`OPTIONS` gives 405, with no
   `Access-Control-*` header).
3. **Origin**: a `POST` or `DELETE` with an `Origin` header must have
   `http://127.0.0.1:<port>`, else 403.
4. **Limits**: a request head of at most 8 KiB, a body of at most 16 KiB
   (Save, Commit and the text of a file) or 2 MiB (Share, D142), 10 seconds to read a request; else the
   connection closes.
5. **No path from the request**: `POST /description` and `POST /commit`
   give the stable name of a part; the server finds the file from the map
   of this server. A name that it does not have gives 404. `POST /read`
   names a file, and the server looks for that exact name in the list of files
   of this map; it opens the name of its list, with no symbolic link followed
   (34a, D813). The server never opens a path that the request gives.
6. **The write**: the description file is written to a temporary file in
   its folder and renamed over the old file. The server checks the text
   with the same rules as `ikarita describe` (a bad text gives 400 with
   the message). git gets its arguments as a list, never through a shell.
7. **The secret of the address** (D1022): the page has the key, so only an
   address with 32 random bytes gives it. The server compares each secret in a
   time that does not depend on the text. The rules are in
   [23c](/spec/23c-open-for-an-agent.md), "Who can open the map".
8. The answers have `X-Content-Type-Options: nosniff`, `Referrer-Policy:
   no-referrer` and a `Content-Security-Policy`. The policy of the page
   allows its inline style and script by hash, `'self'` for the style
   and the script of the edit part and of the text of a file, `img-src data:` for its empty
   icon (so a browser asks no icon of the server), and `connect-src
   'self'`.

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
stopped. Run ikarita open again to save.` and the field keeps the text,
and Share says `The map server stopped. Run ikarita open again to
share.` The list of the changes and the card of an address say it in the
same way ([23c](/spec/23c-open-for-an-agent.md), "When the server stopped"). When another server answers on the
port, the page says `This page is from an older map. Run ikarita open again to …`.
After a Save, the server puts the new text in the page that it serves, so
a reload shows it (29c).

# The size

**(D360, D391)** The style and the script stay at most 180 000 bytes
in each delivery (D336), with no minification. The edit part is in no
delivery: it has at most 24 000 bytes, style and script together, and a
test checks both. The numbers of now are in
[29c](/spec/29c-description-file-page.md), "The size". The data and the
HTML of `example-fleet` stay at most 285 000 bytes (D338).

# The tests

- **Rust, server**: each rule of "Safety" (Host, key, origin, `OPTIONS`,
  the limits, an unknown stable name, the write by rename), the port
  steps when 4317 is busy, the stop.
- **The text of a file**: the tests of [34a](/spec/34a-read-files.md).
- **The edit part and the commit**: the tests of
  [29c](/spec/29c-description-file-page.md).

# Related

- [open for an agent](/spec/23c-open-for-an-agent.md)
- [Read a file in the map](/spec/34a-read-files.md)
- [Description templates](/spec/23a-description-templates.md)
- [The commands: open and the skill](/spec/10c-commands-open-skill.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [The share service: safety](/spec/14f-share-service-safety.md)
- [The interactive page: grounds and tests](/spec/12g-page-grounds-tests.md)
