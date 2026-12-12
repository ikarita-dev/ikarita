---
type: Spec
title: "ikarita v0 spec — the share service"
description: "Specifies the share service of ikarita v0: the Worker and its bucket, the API version 1, the stored object, expiry, limits, the view of each released version, safety, what an operator can see, hosting your own service, and the tests."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T08:21:59+09:00" }
---

This file is the second of five files on sharing. It specifies the share
service: the service that stores locked snapshots and gives the view for a
shared link. It cannot read a snapshot (D83).

The link is in [Sharing: the snapshot and the link](/spec/14a-sharing.md). The lock is in
[Sharing: the lock](/spec/14d-share-lock.md). The commands are in
[Sharing: the commands](/spec/14c-share-commands.md). The shared page, the safety rules of
the view, the headers of each answer and the pages of the service are in
[Sharing: the shared page](/spec/14e-shared-page.md).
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
  and the Worker sets each header in one place.
- Three rate limiting bindings: `POST_LIMIT`, `READ_LIMIT`, `ALL_POSTS`
  ("Limits").
- One cron trigger: `17 3 * * *` (each day at 03:17 UTC; cron triggers run
  in UTC).
- One variable, `REPORT_ADDRESS` ("Abuse").
- The code is in the repository of ikarita, with its licence (D63, D87).

The identifier needs random bytes in the Worker: `getrandom` with its
`wasm_js` back end (the random source of the Workers runtime).

# The API, version 1

The routes, with no other route:

| Method and path | Answer |
| --- | --- |
| `POST /api/v1/shares` | stores a share |
| `GET /api/v1/shares/<id>` | the locked bytes |
| `DELETE /api/v1/shares/<id>` | deletes a share |
| `GET /s/<id>` | the view of the version of that share |
| `GET /v/<version>/<file>` | a file of a view |
| `GET /` | the home page of the service |
| `GET /site/<file>` | a file of the home page and of the error pages |

- `<id>` is 22 characters of `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `_`. Another
  form is `400` with the code `bad-id` (on `/s/`, the page `not-found`).
- `HEAD` is answered as `GET` with no body. Another method on a route is
  `405` with the code `method`. Another path under `/api/` is `404` with
  the code `api-unknown`; another path elsewhere is the page `not-found`.
- The pages `not-found`, `stopped` and `service-error` are HTML pages with
  the words of [Sharing: the shared page](/spec/14e-shared-page.md).
- Each error of the API is JSON with `Content-Type: application/json`:

```json
{ "error": { "code": "too-large", "message": "The locked map is larger than 2097152 bytes (2 MiB)." } }
```

The answer `410` adds `"expires": "<RFC 3339 UTC>"` inside `error`.

## POST /api/v1/shares

The request is the one of
[Sharing: the commands](/spec/14c-share-commands.md).
The service checks in this order and gives the first error:

| Check | Error |
| --- | --- |
| 1. `POST_LIMIT` and `ALL_POSTS` allow the request | `429`, `too-many-requests`, header `Retry-After: 60` |
| 2. `Ikarita-Version` has 1 to 64 characters of `0`–`9`, `a`–`z`, `A`–`Z`, `.`, `-`, `+`, and does not start with `.` | `400`, `bad-version` |
| 3. the view of that version exists ("The views") | `422`, `version-unknown`: `This service has no view for ikarita <version>.` |
| 4. `Ikarita-Days` is a whole number from 1 to 90 | `400`, `bad-days` |
| 5. `Ikarita-Delete-Hash` is 64 lowercase hexadecimal characters | `400`, `bad-delete-hash` |
| 6. `Content-Length` is present and at most 2097152 | `411`, `length-required`, or `413`, `too-large` |
| 7. the body has exactly `Content-Length` bytes, at least 32, and starts with `IKS1` | `400`, `not-locked-data` |

Then:

1. `created` = the time of the service, to the second, in UTC.
   `expires` = `created` + days × 86400 seconds. The time of the service
   decides, never the time of the computer of the developer.
2. Make the identifier: 16 random bytes as base64url with no padding.
3. `put("shares/<id>", body, { onlyIf: { etagDoesNotMatch: "*" },
   httpMetadata: { contentType: "application/octet-stream" },
   customMetadata })`. When the condition fails (the key exists), go to
   step 2; after 3 failures, `500`, `server-error`.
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

## GET /s/<id>

1. `READ_LIMIT` allows the request, else the page `service-error` with
   `429`.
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
   the time of the run; delete them in calls of at most 1000 keys. It stops
   after 40 calls to the bucket in one run; the next run goes on. A failure
   is written to the log of the Worker, with no identifier.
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
the view. Reason: in the prototype, the data of the page of
`example-fleet` (154 parts) is 219489 bytes of JSON, and 25215 bytes after
raw DEFLATE (11.5 %). A snapshot of the product holds more (the map data
with all fields, the change data, two spaces of indent), so about 100 KB
locked for 154 parts is a fair estimate. 2 MiB leaves room for about 20
times that: a repository of some thousands of parts. A larger map is
shared as a file.

## The limit of requests

The rate limiting binding of Workers counts for each key in each
Cloudflare location, for a period of 10 or 60 seconds only, and it is
approximate. It needs no database. The service uses it with these
bindings:

| Binding | Key | Limit | Period | Routes |
| --- | --- | --- | --- | --- |
| `POST_LIMIT` | `post:<sender>` | 5 | 60 s | `POST` and `DELETE` of `/api/v1/shares` |
| `READ_LIMIT` | `read:<sender>` | 120 | 60 s | `GET /s/<id>`, `GET /api/v1/shares/<id>` |
| `ALL_POSTS` | `all` | 300 | 60 s | `POST /api/v1/shares` |

- `<sender>` is the header `CF-Connecting-IP`: an IPv4 address as it is;
  for an IPv6 address, its first 64 bits in the form `2001:db8:1:2::/64`.
  Without the header (a local test), `unknown`.
- The key is given to the binding only. It is never stored or logged.
- `ALL_POSTS` protects the bucket: it limits all new shares in one
  location. A strict limit over all locations needs a Durable Object; v0
  does not have one.

# The views

The service keeps the view of each released version of the tool, and each
share records its version (D84).

- The view of version `<v>` is four files of the assets, served at
  `/v/<v>/`: `view.html`, `ground.js`, `view.css` and `view.js`. It is the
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

# Safety

## The log

The Worker writes no log line with the address of a sender, a header, an
identifier or the size of a share. It writes one line only for a failure
of its own (a failure of the bucket), with the route and the error. The
Workers logs of Cloudflare (`observability`) are off in the configuration
of the service. What Cloudflare itself records about a request is outside
the tool, and the home page says so.

## What an operator can and cannot see

| An operator can see | An operator can never see |
| --- | --- |
| the identifier, the size, the time of creation and of expiry, the version of the tool, the hash of the delete token | the map, the name of the repository, the key, the position |
| at request time: the address of the sender and the headers of the request | the delete token after the request |

A person who opens a link trusts the service that gives the view: a
changed view could read the key. This cost is accepted; own hosting is the
answer for a company that does not accept it (D87, D90).

## Abuse

A locked item is opaque bytes. The tools against abuse are the size limit,
the limits of requests, the expiry and `unshare`. The home page gives the
address of `REPORT_ADDRESS` (for `ikarita.dev`: `report@ikarita.dev`) and
asks for the complete link. The operator deletes a share with
`wrangler r2 object delete <bucket>/shares/<id> --remote`. With an empty
`REPORT_ADDRESS`, the home page shows no report line.

# Hosting your own service

A company can host its own share service (D87, D90):

1. Deploy the Worker of the repository with its own bucket, its own
   domain and its own `REPORT_ADDRESS`; add the lifecycle rule
   (`wrangler r2 bucket lifecycle add <bucket> expire-shares shares/ --expire-days 91`).
2. Put it behind its own sign-in, for the routes `/s/*` and
   `GET /api/v1/shares/*`. The routes `POST /api/v1/shares` and
   `DELETE /api/v1/shares/*` stay open to the network of the company,
   because the tool sends no sign-in header; they carry only locked bytes.
3. Set `IKARITA_SHARE_SERVICE=https://<its domain>` on the computers of
   the developers.

The spec keeps these stable for each service: the API version 1, the
layout `IKS1` of the locked bytes, and the form of the link
`<service>/s/<id>#k=<key>&<position>`. A change to one of them is a new
version (`/api/v2/`, `IKS2`), and the old one keeps working.

**The door for the private link (D90).** Each share is one item with its
own identifier, and the form of the link does not change. A private link
can later add a check of the reader at `GET /s/<id>` and
`GET /api/v1/shares/<id>`, with no change of the link, the lock or the
tool. v0 designs nothing more ([After v0](/spec/17-after-v0.md)).

# The licence and the notice

- The first line of `view.js`, of `ground.js` and of `site.js`, and an
  HTML comment at the top of `view.html`, carry the licence comment line of the local page
  (D64, [The interactive page](/spec/12a-interactive-page.md)).
- The map in a shared page belongs to the owner of its repository; the
  licence of ikarita does not apply to it (D64). The home page says so.

# Tests

The tests run the Worker in the local Workers runtime with `wrangler dev`
(it runs `workerd` with a local bucket) and send HTTP requests to it:

1. Each route and each error of the API, with the exact JSON, status and
   headers; a request of 2097153 bytes gives `413`.
2. Expiry: a share of 1 day, with the time of the service set forward (the
   time comes from one function that the test can replace), answers `410`
   and is deleted; the scheduled handler, called with
   `/cdn-cgi/local/scheduled`, deletes each expired object and no other.
3. The limits: the sixth `POST` in one minute from one address gives `429`.
4. `put` with `etagDoesNotMatch: "*"` on an existing key does not
   overwrite it.
5. The views: a share of a version with no view gives `422`; a share of
   each version in `assets/v/` opens.
6. No answer has `Set-Cookie`.
7. The headers of each route are those of
   [Sharing: the shared page](/spec/14e-shared-page.md) ("The headers").

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D63, D64 | The parts of the service; The licence and the notice |
| D83 | The introduction; The stored object; What an operator can and cannot see |
| D84 | The views; What an operator can and cannot see |
| D85 | Expiry |
| D86 | The parts of the service; Limits |
| D87 | The parts of the service; Hosting your own service |
| D90 | Hosting your own service |

# Related

- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [After v0](/spec/17-after-v0.md)
