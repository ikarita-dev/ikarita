---
type: Spec
title: "ikarita v0 spec — the share service"
description: "Specifies the share service of ikarita v0: the Worker and its bucket, the API version 1, the time of the service, the stored object, expiry, limits, the view of each released version, the licence notice, and the tests."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T17:50:55+09:00" }
---

This file is the second of six files on sharing. It specifies the share
service: the service that stores locked snapshots and gives the view for a
shared link. It cannot read a snapshot (D83).

The link is in [Sharing: the snapshot and the link](/spec/14a-sharing.md). The lock is in
[Sharing: the lock](/spec/14d-share-lock.md). The commands are in
[Sharing: the commands](/spec/14c-share-commands.md). The shared page, the safety rules of
the view, the headers of each answer and the pages of the service are in
[Sharing: the shared page](/spec/14e-shared-page.md). The log, what an
operator can see, abuse and own hosting are in
[The share service: safety and own hosting](/spec/14f-share-service-safety.md).
The crate of the service in the workspace is in
[The repository of ikarita](/spec/16a-repository.md); the steps of a
release are in [The tests and the release](/spec/16b-tests-release.md).

# The parts of the service

- One Cloudflare Worker, written in Rust with the `worker` crate
  (`workers-rs`, `Apache-2.0`), built with `worker-build` (D86).
- One R2 bucket, bound as `SHARES`. No database, no account, no cookie
  (D83, D86).
- The static files of the views and of the site, bound as `ASSETS`, with
  `run_worker_first = true`, so that each request goes through the Worker
  and the Worker sets each header in one place, and with
  `html_handling = "none"`, so that the assets never redirect or drop
  `.html` from a path: `/v/<v>/view.html` is served as it is.
- Three rate limiting bindings: `POST_LIMIT`, `READ_LIMIT`, `ALL_POSTS`
  ("Limits").
- One cron trigger: `17 3 * * *` (each day at 03:17 UTC; cron triggers run
  in UTC).
- Two variables: `REPORT_ADDRESS`
  ([The share service: safety and own hosting](/spec/14f-share-service-safety.md)),
  and `LOCAL_PAGES` ("A share from a local page"; `on` in
  `wrangler.toml`). Only `[env.test]` sets a third variable,
  `TEST_NOW_OFFSET` ("The time of the service").
- The code is in the repository of ikarita, with its licence (D63, D87).

The identifier needs random bytes in the Worker: `getrandom` with its
`wasm_js` back end (the random source of the Workers runtime). In
`getrandom` 0.4 (0.4.4 in `Cargo.lock`), the crate feature `wasm_js`
alone selects that back end for `wasm32-unknown-unknown`: its README and
its CHANGELOG need no `rustflags`. So the service has no
`share-service/.cargo/config.toml`. A newer version of `getrandom` is
checked again against its documentation.

The code of the service is written against one seam, `Platform` (the
bucket, the three rate limiting bindings, the assets, the random source
and the log), and one request type. `cloudflare.rs` binds them to the
Workers runtime; the unit tests give a stand-in that counts the limits
exactly, can make the bucket fail, and records the log ("Tests").

## The time of the service

The Worker takes the time from one function only: the current time of the
runtime, in whole seconds, UTC, plus `TEST_NOW_OFFSET` seconds. With no
`TEST_NOW_OFFSET`, the offset is 0. `TEST_NOW_OFFSET` is a whole number,
which can be negative; another value is an error of the configuration,
and each request answers `500`, `server-error`. Only the `[env.test]`
section of `wrangler.toml` sets it (`TEST_NOW_OFFSET = "0"`), so the
deployed service never has it. A test that needs a different time starts
the service with `wrangler dev --env test --var TEST_NOW_OFFSET:<seconds>`.
Each rule of this file that says "the time of the service" uses this
function.

# The API, version 1

The routes, with no other route:

| Method and path | Answer |
| --- | --- |
| `POST /api/v1/shares` | stores a share |
| `GET /api/v1/shares/<id>` | the locked bytes |
| `DELETE /api/v1/shares/<id>` | deletes a share |
| `OPTIONS /api/v1/shares`, `OPTIONS /api/v1/shares/<id>` | only the preflight of a local page ("A share from a local page") |
| `GET /s/<id>` | the view of the version of that share |
| `GET /v/<version>/<file>` | a file of a view |
| `GET /`, `/privacy`, `/guide/`, `/guide/<page>`, `/docs/`, `/docs/<page>` | a page of the site (D180, 39a) |
| `GET /guide`, `/docs` | `301` to `/guide/`, `/docs/` |
| `GET /guide/commands`, `/guide/how-it-works`, `/guide/shared-links` | `301` to the page of the same name under `/docs/` (39a) |
| `GET /example` | the live map of the home page |
| `GET /site/<path>`, `/robots.txt` | a file of the site |

- `<id>` is 22 characters of `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `_`. Another
  form is `400` with the code `bad-id` (on `/s/`, the page `not-found`
  with `404`). The service checks the form first, before a limit counts
  the request and before the bucket.
- `HEAD` is answered as `GET` with no body. `OPTIONS` with
  `Origin: null` on the two write routes is a preflight, when
  `LOCAL_PAGES` is `on`. Another method on a route (also each other
  `OPTIONS`) is `405` with the code `method`, and `Allow` names the methods of the route
  (`POST`; `GET, HEAD, DELETE`; or `GET, HEAD`). Another path under `/api/` is `404` with
  the code `api-unknown`; another path under `/s/` is
  the page `not-found`, and another path elsewhere is the page `no-page`
  with `404` (`This page does not exist`, 14e).
- The pages `not-found`, `no-page`, `stopped` and `service-error` are HTML pages with
  the words of [Sharing: the shared page](/spec/14e-shared-page.md).
  `cargo xtask view` writes each one to `assets/site/<name>.html`. The
  file `stopped.html` holds the token `{{DATE}}` in place of `<date>`.
  The Worker replaces it with the date of `expires` as `YYYY-MM-DD`
  (UTC), escaped as text (`&`, `<`, `>`, `"` and `'` as entities). The
  privacy page `privacy.html` holds the token `{{REPORT}}`: the Worker
  replaces it with the report line of `REPORT_ADDRESS`, escaped in the same
  way, or with a line that says that there is no address
  ([The share service: safety and own hosting](/spec/14f-share-service-safety.md)).
  No other page has a token.
- A page of the site is a file of `assets/site/`: `home.html`,
  `privacy.html`, `guide/<page>.html` (`/guide/` is `start.html`), `docs/<page>.html`
  (`/docs/` is `index.html`) and
  `example.html` (`/example/rails` is `example-rails.html`). `<page>` is 1 to 40 characters of `a`–`z` and `-`.
  `GET /site/<path>` answers only the types of a file of a page (`css`,
  `js`, `woff2`, `webp`, `png`, `svg`, `txt`), with no segment that starts
  with a dot; each other path, also the `.html` file of a page, is the page
  `no-page`. `GET /v/<v>/<file>` answers only the files of
  a view, for a `<v>` of the form of `Ikarita-Version`.
- When the file of a page of an error is missing, the Worker answers a
  minimal HTML page with the words of `service-error`.
- Each error of the API is JSON with `Content-Type: application/json`:

```json
{ "error": { "code": "too-large", "message": "The locked map is larger than 2097152 bytes (2 MiB)." } }
```

The answer `410` adds `"expires": "<RFC 3339 UTC>"` inside `error`. The
messages of the other codes:

| Code | Message |
| --- | --- |
| `too-many-requests` | `This address sent too many requests. Wait 60 seconds, then try again.` |
| `bad-version` | `The header of the version is 1 to 64 characters of 0-9, a-z, A-Z, ., - and +, and does not start with a dot.` |
| `bad-days` | `The number of days is a whole number from 1 to 90.` |
| `bad-delete-hash` | `The hash of the delete token is 64 lowercase hexadecimal characters.` |
| `length-required` | `The request has no Content-Length.` |
| `not-locked-data` | `The body is not locked data: it must have exactly Content-Length bytes, at least 32, and start with IKS1.` |
| `bad-id` | `The identifier of a share is 22 characters of A-Z, a-z, 0-9, - and _.` |
| `not-found` | `This shared map does not exist.` |
| `stopped` | `This shared link stopped on <YYYY-MM-DD> UTC.` |
| `bad-delete-token` | `The delete token is 43 characters of A-Z, a-z, 0-9, - and _.` |
| `wrong-delete-token` | `The delete token is not the token of this share.` |
| `method` | `The method <method> is not allowed on this path.` |
| `api-unknown` | `The API has no such path.` |
| `server-error` | `The share service had an error. Try again later.` |

The forms of the values of the headers, the routes and the limits are in
the module `api` of `ikarita-share`, which the tool also uses (`16a`).

## POST /api/v1/shares

The request is the one of
[Sharing: the commands](/spec/14c-share-commands.md).
The service checks in this order and gives the first error:

| Check | Error |
| --- | --- |
| 1. `POST_LIMIT` and `ALL_POSTS` allow the request (`ALL_POSTS` counts only a request that `POST_LIMIT` allowed) | `429`, `too-many-requests`, header `Retry-After: 60` |
| 2. `Ikarita-Version` has 1 to 64 characters of `0`–`9`, `a`–`z`, `A`–`Z`, `.`, `-`, `+`, and does not start with `.` | `400`, `bad-version` |
| 3. the view of that version exists ("The views") | `422`, `version-unknown`: `This service has no view for ikarita <version>.` |
| 4. `Ikarita-Days` is a whole number from 1 to 90, in plain decimal (no sign, no leading zero, no space) | `400`, `bad-days` |
| 5. `Ikarita-Delete-Hash` is 64 lowercase hexadecimal characters | `400`, `bad-delete-hash` |
| 6. `Content-Length` is present (only digits) and at most 2097152 | `411`, `length-required`, or `413`, `too-large` |
| 7. the body has exactly `Content-Length` bytes, at least 32, and starts with `IKS1` | `400`, `not-locked-data` |

Then:

1. `created` = the time of the service, to the second, in UTC.
   `expires` = `created` + days × 86400 seconds. The time of the service
   decides, never the time of the computer of the developer.
2. Make the identifier: 16 random bytes as base64url with no padding.
3. `put("shares/<id>", body, { httpMetadata: { contentType:
   "application/octet-stream" }, customMetadata })`, a plain `put` with
   no condition. The identifier has 128 random bits, so two shares never
   get the same one. A failure of the bucket is `500`, `server-error`.
4. Answer `201` with `Cache-Control: no-store`:

```json
{
  "id": "3q2-7wAAAAC-ASNFZ4mrzQ",
  "url": "https://ikarita.dev/s/3q2-7wAAAAC-ASNFZ4mrzQ",
  "created": "2026-12-13T08:15:42Z",
  "expires": "2027-01-12T08:15:42Z",
  "bytes": 49357
}
```

`url` is the origin of the request (scheme, host and port) + `/s/<id>`.
So a service on a different domain needs no setting.

## GET /api/v1/shares/<id>

1. `READ_LIMIT` allows the request, else `429`.
2. `get("shares/<id>")`. None: `404`, `not-found`.
3. `expires` is not after the time of the service: delete the object, then
   `410`, `stopped`.
4. `200` with the bytes, `Content-Type: application/octet-stream`,
   `Ikarita-Created`, `Ikarita-Expires` and `Ikarita-Version` (the values
   of the metadata).

## DELETE /api/v1/shares/<id>

1. `POST_LIMIT` allows the request, else `429`.
2. `Ikarita-Delete-Token` is 43 characters of base64url, else `400`,
   `bad-delete-token`.
3. `head("shares/<id>")`. None: `404`, `not-found`.
4. Compare the SHA-256 of the ASCII bytes of the token with `deleteHash`,
   in constant time. Different: `403`, `wrong-delete-token`.
5. Delete the object. `expires` in the past: `410`, `stopped`. Else `204`.

## A share from a local page

The button `Share` of the local page sends `POST /api/v1/shares` and
`DELETE /api/v1/shares/<id>` from a page of a file
([Sharing: the commands](/spec/14c-share-commands.md), "Share from the
page"). Its browser sends `Origin: null`, and a preflight first, because
the request has the headers `Ikarita-*` and the content type
`application/octet-stream`. When the variable `LOCAL_PAGES` is `on`
(D193), and only for a request with `Origin: null`:

- `OPTIONS /api/v1/shares` answers `204` with no body, the headers of
  each answer (14e), `Cache-Control: no-store`, and
  `Access-Control-Allow-Origin: null`,
  `Access-Control-Allow-Methods: POST`,
  `Access-Control-Allow-Headers: Content-Type, Ikarita-Version, Ikarita-Days, Ikarita-Delete-Hash`,
  `Access-Control-Max-Age: 600` and `Vary: Origin`.
- `OPTIONS /api/v1/shares/<id>` answers the same with
  `Access-Control-Allow-Methods: DELETE` and
  `Access-Control-Allow-Headers: Ikarita-Delete-Token`.
- Each answer of `POST /api/v1/shares` and of
  `DELETE /api/v1/shares/<id>`, also an error, gets
  `Access-Control-Allow-Origin: null` and `Vary: Origin`, so that the
  page can read it.
- A preflight is not counted in a limit, and it does not read the bucket.
- No answer has `Access-Control-Allow-Credentials`. No other route, no
  `GET` of a share, and no other origin gets a header of CORS. With
  another value of `LOCAL_PAGES` (or none), no answer has one, and
  `OPTIONS` is `405`.

`Origin: null` is not a guard: a page of any site can send it from a
sandboxed frame. It only says that the request comes from a page. The
guards of a share stay the size limit, the limits of requests, the
expiry and the key
([The share service: safety and own hosting](/spec/14f-share-service-safety.md)).

## GET /s/<id>

1. `READ_LIMIT` allows the request, else the page `service-error` with
   `429` and `Retry-After: 60`.
2. `head("shares/<id>")`. None: the page `not-found`, `404`.
3. Expired: delete the object, then the page `stopped`, `410`.
4. Answer the file `/v/<version>/view.html` of the assets, with `200`.
   When it is missing: the page `service-error`, `500`.

The view takes the identifier from the path of the page, and the key and
the position from the part after `#`
([Sharing: the shared page](/spec/14e-shared-page.md)).

# The stored object

- The key of the object is `shares/<id>`. Its body is the locked bytes, as
  the tool sent them.
- Its custom metadata (all strings):

| Key | Value |
| --- | --- |
| `layout` | `1` (the layout `IKS1`) |
| `version` | the version of the tool |
| `created` | RFC 3339 UTC, to the second |
| `expires` | RFC 3339 UTC, to the second |
| `deleteHash` | the SHA-256 of the delete token, 64 lowercase hexadecimal characters |

Nothing else is stored: no address of the sender, no `User-Agent`, no name
of a repository.

# Expiry

A link stops after 30 days by default, after 1 to 90 days by the choice of
the developer (D85). Three guards delete a share after its time:

1. **A read after the time.** `GET` and `DELETE` of the API and `GET /s/`
   check `expires` against the time of the service. An expired share is
   deleted and answered as stopped. So a link never opens after its time.
2. **The scheduled handler**, at each run of the cron trigger: list
   `shares/` with `include: ["customMetadata"]`, page by page with the
   cursor (1000 keys a page); collect each key whose `expires` is not after
   the time of the run; delete them in calls of at most 1000 keys. The
   handler deletes the keys of each page before it lists the next page, so
   each delete call has at most 1000 keys and each run makes progress. It
   stops after 40 calls to the bucket in one run (a list or a delete
   counts one); the next run goes on. A key whose `expires` is missing or
   not in its form is left for guard 3. A failure is written to the log of
   the Worker, with no identifier, and ends the run.
3. **A lifecycle rule** of the bucket: delete each object under `shares/`
   91 days after its upload. R2 deletes an object within 24 hours after
   that time. This is the last guard, for an object that the other two
   missed.

# Limits

The service holds only locked data, with a size limit and a limit of
requests for each sender (D86).

## The size limit

The locked bytes are at most 2097152 bytes (2 MiB); the plain text before
the lock is at most 33554432 bytes (32 MiB), checked by the tool and by
the view (D142). Reason: in the prototype, the data of the page of
`example-fleet` (154 parts) is 219489 bytes of JSON, and 25215 bytes after
raw DEFLATE (11.5 %). A snapshot of the product holds more (the map data
with all fields, the change data), so about 100 KB
locked for 154 parts is a fair estimate. 2 MiB leaves room for about 20
times that: a repository of some thousands of parts. A larger map is
shared as a file.

## The limit of requests

The rate limiting binding of Workers counts for each key in each
Cloudflare location, for a period of 10 or 60 seconds only, and it is
approximate. It needs no database. The service uses it with these
bindings (D142):

| Binding | Key | Limit | Period | Routes |
| --- | --- | --- | --- | --- |
| `POST_LIMIT` | `post:<sender>` | 5 | 60 s | `POST` and `DELETE` of `/api/v1/shares` |
| `READ_LIMIT` | `read:<sender>` | 120 | 60 s | `GET /s/<id>`, `GET /api/v1/shares/<id>` |
| `ALL_POSTS` | `all` | 300 | 60 s | `POST /api/v1/shares` |

- `<sender>` is the header `CF-Connecting-IP`: an IPv4 address as it is;
  for an IPv6 address, its first 64 bits in the form `2001:db8:1:2::/64`
  (each of the four groups in lowercase hexadecimal with no leading zero).
  Without the header, or with a value that is not an address, `unknown`.
  The local runtime of `wrangler dev` sets the header itself to
  `127.0.0.1` when the client sends none, and keeps the value that a
  client sends; so each test sends its own address.
- The key is given to the binding only. It is never stored or logged.
- A preflight (`OPTIONS`) is not counted ("A share from a local page").
- `ALL_POSTS` protects the bucket: it limits all new shares in one
  location. A strict limit over all locations needs a Durable Object; v0
  does not have one.

# The views

The service keeps the view of each released version of the tool, and each
share records its version (D84).

- The view of version `<v>` is six files of the assets, served at
  `/v/<v>/`: `view.html`, `ground.js`, `view.css`, `view.js`, and for a
  narrow screen `phone.css` and `phone.js` ([12h](/spec/12h-page-narrow.md);
  a view before it has no such file, and its address answers 404). It is the
  same HTML, style and scripts as the local page of that version, without
  data (D84); the local page holds them inside one file
  ([The interactive page](/spec/12a-interactive-page.md)).
- `view.html` loads `/v/<v>/ground.js` first in its head (no `defer`),
  then `/v/<v>/view.css` and `/v/<v>/view.js`, with absolute paths. It
  holds no inline script and no inline style, so the content policy needs
  no hash ([Sharing: the shared page](/spec/14e-shared-page.md)).
- The folder of the service in the repository holds
  `share-service/assets/v/<v>/` for each released version. A folder is added at a release and is never changed
  or removed. So old links continue to work (D84).
- The service knows the versions it has from its assets only: a version
  exists when `/v/<v>/view.html` exists. There is no second list.
- A release of the tool must, in this order: build the view of the new
  version; add `share-service/assets/v/<v>/` to the repository; deploy the service; check
  that `GET /v/<v>/view.html` answers `200` on the public service; then
  publish the tool. So the service has the view before a person can send a
  share of that version. [The tests and the release](/spec/16b-tests-release.md)
  owns the release steps.

# Safety and own hosting

The log of the Worker, what an operator can see, abuse, and a share
service of a company are in
[The share service: safety and own hosting](/spec/14f-share-service-safety.md).

# The licence and the notice

- The first line of `view.js`, of `ground.js` and of `site.js`, and an
  HTML comment at the top of `view.html`, carry the licence comment line of the local page
  (D64, [The interactive page](/spec/12a-interactive-page.md)). In
  `ground.js` the text of
  [The grounds](/spec/12g-page-grounds-tests.md) follows that first line;
  `12g` gives both lines.
- The map in a shared page belongs to the owner of its repository; the
  licence of ikarita does not apply to it (D64). The home page says so.

# Tests

The unit tests of the Worker code run natively with the stand-in of the
seam (`cargo test -p ikarita-share-service`): each check of `POST` in its
order, `GET` and `DELETE`, the headers and the `Cache-Control` of each
route, the pages, the time offset, the exact limit of test 3, the log of
[The share service: safety and own hosting](/spec/14f-share-service-safety.md)
with a bucket that fails, and the scheduled handler (each expired share
and no other; at most 40 calls in one run).

The tests of `tests/share.rs` run the Worker in the local Workers runtime
with `wrangler dev` (it runs `workerd` with a local bucket) and send HTTP
requests to it. A body shorter than its `Content-Length` never reaches
the Worker there: the proxy of the local runtime answers `500` itself.
Only the unit test checks that case. The tests:

1. Each route and each error of the API, with the exact JSON, status and
   headers; a request of 2097153 bytes gives `413`.
2. Expiry: a share of 1 day, made at the offset 0, then read with the
   service started again with the offset `86400`, answers `410` and is
   deleted; the page `/s/<id>` of an expired share is `stopped.html` with
   the date of `expires` as `YYYY-MM-DD`; the scheduled handler, called
   with `/cdn-cgi/local/scheduled`, deletes each expired object and no
   other.
3. The limits, in two parts. A unit test of the Worker code, with a
   stand-in of the rate limiting binding that counts exactly, checks that
   the sixth `POST` in one minute from one sender gives `429` with
   `Retry-After: 60`, and the key of each binding. Against the local
   runtime, the binding is approximate, so the test checks only that at
   least one of 20 quick `POST`s from one address gets `429`.
4. Two shares of the same bytes get two different identifiers and two
   objects.
5. The views: a share of a version with no view gives `422`; a share of
   each version in `assets/v/` opens; `GET /v/<v>/view.html` answers the
   file with no redirect (`html_handling = "none"`).
6. No answer has `Set-Cookie`.
7. The headers of each route are those of
   [Sharing: the shared page](/spec/14e-shared-page.md) ("The headers").
8. A share from a local page (`tests/share/cors.rs`, and the unit tests
   of `cors_tests.rs`): the two preflights with their exact headers; ten
   preflights and then five `POST` from one sender all pass (a preflight
   is not counted); `POST` and `DELETE` with `Origin: null` get
   `Access-Control-Allow-Origin: null`, also an error `429`; a `GET` of
   a share, an `OPTIONS` of `/s/<id>`, a request with no `Origin` and one
   with another origin get none; with `LOCAL_PAGES` `off` the preflight
   is `405` and no answer has the header.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D63, D64 | The parts of the service; The licence and the notice |
| D83 | The introduction; The stored object |
| D84 | The views |
| D85 | Expiry |
| D86 | The parts of the service; Limits |
| D87 | The parts of the service |
| D142 | Limits |
| D193 | The parts of the service (`LOCAL_PAGES`); The API, version 1; A share from a local page; Limits |

# Related

- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The share service: safety and own hosting](/spec/14f-share-service-safety.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [After v0](/spec/17-after-v0.md)
