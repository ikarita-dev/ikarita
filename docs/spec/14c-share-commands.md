---
type: Spec
title: "ikarita v0 spec — sharing: the commands"
description: "Specifies ikarita share as far as sharing goes, its request, output and errors, the local record of shares, ikarita unshare and share --list."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T14:52:34+09:00" }
---

This file is the third of six files on sharing. It specifies the steps
of `ikarita share`, its output and its errors, the local record of the
shares that a computer made, `ikarita unshare`, `ikarita share --list`,
and the same share made by the button `Share` of the local page.

The snapshot and the link are in [Sharing: the snapshot and the link](/spec/14a-sharing.md). The lock
is in [Sharing: the lock](/spec/14d-share-lock.md). What the browser does with a link
is in [Sharing: the shared page](/spec/14e-shared-page.md). The
API of the service is in [The share service](/spec/14b-share-service.md).
The full reference of the options, the exit codes and the form of the JSON
output is in [The commands: the common rules](/spec/10a-commands.md) and
[The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md).
[The commands: JSON and messages](/spec/10d-commands-output.md) owns the
code and the text of each message; this file says when each one happens
and copies the texts.

# ikarita share

```text
ikarita share [position] [--days <n>] [--service <address>] [--since <revision>] [--json]
ikarita share --list [--json]
```

`share`, `unshare` and `comment --link` (D1122, [37b](/spec/37b-comment-command.md)) are the only
commands that use the network (D84). `comment --link` does steps 3 to 9 for the view Change and 7 days.
`share --list` uses no network. The page of `open` uses the network only
after a click on its button `Share` ("Share from the page", D192).

## The steps

1. Check the options. `--days` is a whole number from 1 to 90; the default
   is 30 (D85). Else stop with `bad-days`:
   `ikarita: --days must be a whole number from 1 to 90, not '<value>'.`
   Check the address of the service (`bad-service`,
   [Sharing: the snapshot and the link](/spec/14a-sharing.md)). Check the
   position with the steps 1 to 3 of "The position text" of `10a`
   (`bad-position`). Then read the local record: a damaged record stops
   the command with `shares-damaged`, and a record that cannot be read
   with `read-failed` (`<path> cannot be read (<message of the system>)`),
   so that the tool never makes a share whose delete token it cannot
   keep. With no `HOME`, there is no record to read.
2. Find the repository (`git rev-parse --show-toplevel`), and do the
   repair of the setup and the check of the hooks (D70, D121) of
   [The commands: the common rules](/spec/10a-commands.md). A position
   that is not valid stops with `bad-position`:
   `ikarita: the position '<text>' is not valid: <reason>.`
3. Make the map of now, the map of the compared point of `--since` or of
   the default, the change and the ages, as `open` does (D80, D89). Then
   check the position with step 4 of "The position text" (as `10c` does
   for `open`); a failure stops with `bad-position`, before any network
   request. Make the snapshot with the same code as `open`, with
   `mode` = `shared` and `start` = the canonical text of the position.
4. Lock it (the steps of the tool in
   [Sharing: the lock](/spec/14d-share-lock.md)).
   The limits of the plain text and of the locked bytes are checked here,
   before any network request.
5. Make a delete token (a failure of the random source of the system is
   the error `internal`): 32 bytes from the random source of the system,
   written as base64url with no padding (43 characters). Its hash is the
   SHA-256 of the 43 ASCII bytes of that text, as 64 lowercase
   hexadecimal characters.
6. Send the request below. Do not follow a redirect: an answer `3xx` is an
   error (`share-answer`).
7. On `201`, read the answer. Check that `id` has the form of an
   identifier, that `url` is exactly `<address>/s/<id>`, and that
   `created` and `expires` have the form `YYYY-MM-DDTHH:MM:SSZ`. Else the
   error `share-answer`. The tool reads at most 1 MiB of an answer.
8. Write the record of the share ("The local record"). When the record
   cannot be written, print on standard error the warning
   `record-not-written`
   `ikarita: the share was made, but this computer could not record its delete key (<reason>). It cannot be deleted before it stops on <date>.`
   and continue; the exit code stays 0. `<date>` is the date of
   `expires`, `YYYY-MM-DD`. `<reason>` is the message of the system, with
   no `(os error <n>)`; `HOME is not set`; or `<path> is damaged` when the
   record became damaged after step 1.
9. Make the link: `url` + `#k=` + the key + (`&` + the position, when the
   position is not empty).
10. Print the result. Forget the key.

## The request

`share` sends exactly one request, with the locked bytes and three headers
of its own. It sends nothing else about the repository or the computer.

```text
POST <address>/api/v1/shares HTTP/1.1
Host: <host of the address>
User-Agent: ikarita/<version of the tool>
Content-Type: application/octet-stream
Content-Length: <number of the locked bytes>
Ikarita-Version: <version of the tool>
Ikarita-Days: <days>
Ikarita-Delete-Hash: <64 hexadecimal characters>

<the locked bytes>
```

- The three headers of its own are `Ikarita-Version`, `Ikarita-Days` and
  `Ikarita-Delete-Hash`. `Host`, `User-Agent`, `Content-Type` and
  `Content-Length` are the headers that each HTTP request has. No cookie,
  no `Authorization`, no `Accept`, no `Accept-Encoding`, no other header.
- The time limit is 10 seconds to connect and 60 seconds for the whole
  request. A time-out stops the command (`share-timeout`).
- The tool uses TLS with the root certificates of the system, so a
  company that has its own certificate authority works: at each `https`
  request it loads them with `rustls-native-certs` (the keychains on
  macOS, the files of the system on Linux). An `http` address (only on
  `localhost`, 14a) loads no certificate.
- It obeys the environment variables of a proxy: `HTTPS_PROXY`, else
  `ALL_PROXY` (each also in lowercase; an empty value counts as not set).
  `NO_PROXY` (or `no_proxy`) is a list of entries joined with `,`: `*`
  is each host; another entry is a host or a domain, with or without a
  `.` at its start and with or without a port, and names that host and
  each host under it. A proxy address that is not valid is the error
  `share-network` with the reason
  `the proxy address in <variable> is not valid`. `HTTP_PROXY` is not
  read.
- The HTTP client is `ureq` 3.6 (`MIT OR Apache-2.0`, with no default
  feature and the feature `rustls-no-provider`) with `rustls` 0.23
  (`Apache-2.0 OR ISC OR MIT`), its `ring` provider (`ring`:
  `Apache-2.0 AND ISC`) and `rustls-native-certs` 0.8
  (`Apache-2.0 OR ISC OR MIT`). The builder checks these licences in
  `Cargo.lock`. Two notes of step 20: `rustls-platform-verifier`, which
  this file named before, brings on `wasm32` the crate `webpki-root-certs`
  (`CDLA-Permissive-2.0`), a licence that is not in the list of
  [The libraries](/spec/16d-libraries.md); `cargo deny` checks each
  target, so the tool uses `rustls-native-certs`. And `rustls` 0.23.48
  marks its `ring` provider as deprecated, because it has no post-quantum
  key exchange; the tool keeps `ring` (the other provider, `aws-lc-rs`,
  is a large C build), with the warning allowed in one place.

## The output

```text
Shared the map of example-shop at commit 3f2a9c1, with changes that are not committed.
https://ikarita.dev/s/3q2-7wAAAAC-ASNFZ4mrzQ#k=AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8&view=impact&open=crate:shop-api
Sent 49357 bytes of locked data to https://ikarita.dev.
The link stops on 2027-01-12 (UTC). To delete it before: ikarita unshare 3q2-7wAAAAC-ASNFZ4mrzQ
Each person who has the complete link can open the map and read the names of the files.
New code in no commit can be on the map as a box. No other file that is in no commit is named.
```

- The last line is there only when `uncommitted` is true (14a, D780).
- Line 1 ends with `.` and no clause when `uncommitted` is false. With no
  commit, line 1 is
  `Shared the map of <name>, with no commit yet.`
- Line 2 is the link alone, so that a person or a script can copy it.
- The date of line 4 is the date of the `expires` of the answer, in UTC
  (D84, D85).
- When the warning `record-not-written` happened, line 4 is
  `The link stops on <date> (UTC).`, with no offer of `unshare`, because
  this computer has no delete key.
- Each date that `share`, `share --list` and `unshare` print is
  `YYYY-MM-DD`, in UTC. The JSON output keeps the full RFC 3339 time.

With `--json`, standard output is (the form of `10a`):

```json
{
  "share": {
    "id": "3q2-7wAAAAC-ASNFZ4mrzQ",
    "link": "https://ikarita.dev/s/3q2-7wAAAAC-ASNFZ4mrzQ#k=AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8&view=impact&open=crate:shop-api",
    "service": "https://ikarita.dev",
    "bytes": 49357,
    "created": "2026-12-13T08:15:42Z",
    "expires": "2027-01-12T08:15:42Z",
    "repository": "example-shop",
    "commit": {
      "id": "3f2a9c1e5b7d…"
    },
    "uncommitted": true,
    "recorded": true,
    "warnings": []
  }
}
```

`commit` has the shape of the snapshot: `{ id }`, or null with no commit
(the snapshot has no `commit.date` since D162). The keys are in this
order; the delete token and the key are never in the result, only in the
link.

## The errors

Each error stops the command with exit code 2 and nothing shared, except
where it says otherwise. With `--json`, the error is the error object of
`10a`: `{ "error": { "code", "message", "details" } }`, with the code of
the table and `details` `[]`.

| Code | When | Message |
| --- | --- | --- |
| `too-large` | the plain text is larger than 32 MiB, or the locked bytes are larger than 2 MiB (checked by the tool, or `413` from the service) | `ikarita: the locked map is <n> bytes; the share service accepts at most 2097152 bytes (2 MiB). Share the page as a file: "ikarita open --out <file>".` (for the plain text: `the map is <n> bytes before the lock; the limit is 33554432 bytes (32 MiB)`) |
| `share-network` | no connection (name not found, refused, TLS error) | `ikarita: cannot reach the share service at <address>: <reason>. Nothing was shared. Check the network, then run the command again.` |
| `share-timeout` | the time limit ends | `ikarita: the share service at <address> did not answer in 60 seconds. If it stored the map, nobody can open it, because the key is not kept; it stops by itself. Run the command again.` |
| `version-unknown` | `422` with this code | `ikarita: the share service at <address> has no view for ikarita <version>. Install a released version of ikarita, or send to your own service with --service.` |
| `too-many-requests` | `429` | `ikarita: the share service received too many shares from this address. Wait <s> seconds, then run the command again.` (`<s>` from `Retry-After`; 60 when absent) |
| `share-refused` | each other answer `4xx` or `5xx` with the JSON error of the API | `ikarita: the share service refused the map: <message of the service> (<code of the service>).` |
| `share-answer` | an answer that is not an answer of the API (no JSON error, a redirect, another `2xx` than `201`, a wrong `id`, `url`, `created` or `expires`) | `ikarita: the answer of <address> (HTTP <status>) is not an answer of an ikarita share service. Check the address.` |

# The local record

The tool keeps the delete token of each share on the computer of the
developer, outside the repository (D85). It does not keep the key of the
link, so the record cannot give the link again.

- The file is `shares.json` in the data folder of the user:
  `$XDG_DATA_HOME/ikarita/shares.json` when `XDG_DATA_HOME` is an
  absolute path, else `~/.local/share/ikarita/shares.json` on Linux;
  `~/Library/Application Support/ikarita/shares.json` on macOS. `~` is
  `HOME`; with no `HOME` (or an empty one) there is no record: `share`
  gives the warning `record-not-written`, `share --list` lists no share,
  and `unshare` gives `share-unknown`.
- The folder has the mode 700 and the file has the mode 600 (only the
  user can read it). The tool makes them with these modes, and sets the
  modes again at each write.
- A write takes an exclusive lock on `shares.json.lock` in the same folder
  (`std::fs::File::lock`; the file has the mode 600 and stays), reads the
  file, changes it, writes a temporary file
  `.shares.json.tmp-<process id>` with the mode 600 in the same folder,
  and renames it over `shares.json`. So two commands at the same time
  lose no record.
- Each write also removes the records whose `expires` is not after the
  time of the computer, and sorts the records.
- The file is written as the JSON of `10a` (two spaces of indent, the
  keys in the order of the listing below, one LF at the end).
- A file that is not a record of this form is damaged and is not
  overwritten: not JSON, a `format` that is not 1, a missing or unknown
  key, or a value out of its form (an `id` that is not an identifier, a
  `service` that is not a normalised address, a `deleteToken` that is not
  43 characters of base64url, a time that is not `YYYY-MM-DDTHH:MM:SSZ`).
  The command stops with
  `shares-damaged`: `ikarita: the record of shares <path> is damaged. Move it away, then run the command again.`

```json
{
  "format": 1,
  "shares": [
    {
      "id": "3q2-7wAAAAC-ASNFZ4mrzQ",
      "service": "https://ikarita.dev",
      "deleteToken": "QEFCQ0RFRkdISUpLTE1OT1BRUlNUVVZXWFlaW1xdXl8",
      "created": "2026-12-13T08:15:42Z",
      "expires": "2027-01-12T08:15:42Z",
      "repository": "example-shop",
      "commit": "3f2a9c1e5b7d…"
    }
  ]
}
```

`commit` is the full commit of the snapshot, or null when the repository
had no commit. `shares` is sorted by `created`, the newest first. The service stores only
the hash of the delete token, never the token
([The share service](/spec/14b-share-service.md)).

Only the computer that made a share can delete it before its time. This
is a cost that the owner accepted: a lost or deleted record means that the
share stops only at its date.

# ikarita share --list

Lists the shares of the record whose `expires` is in the future, newest
first, one line each. It uses no network and does not write the record.

```text
3q2-7wAAAAC-ASNFZ4mrzQ  example-shop  3f2a9c1  made 2026-12-13  stops 2027-01-12  https://ikarita.dev
```

The commit column is the short commit, or `-` when `commit` is null.
The columns are joined with two spaces, with no padding. A record that is
damaged stops with `shares-damaged`; with no record (or no `HOME`), the
list is empty. `--list` cannot go with a position (the usage error
`--list cannot go with a position`), `--days`, `--service` or `--since`.

With no share: `This computer has no share that has not stopped yet.`
With `--json`: `{ "shares": { "items": [ { "id", "service", "created",
"expires", "repository", "commit" } ], "warnings": [] } }`; `commit` is
the full commit of the record, or null. The delete token is never
printed.

# ikarita unshare

```text
ikarita unshare <link or identifier> [--json]
```

`unshare` needs no repository. It deletes the share now (D85).

1. Read the argument. When it starts with `https://` or `http://`, it is a
   link: its path must be `/s/<identifier>`; the service is its scheme,
   host and port; the part after `#` is ignored. Else it must be an
   identifier (22 characters of base64url). Else stop with
   `bad-share-argument`:
   `ikarita: '<argument>' is not a shared link or an identifier.`
   The service of a link is checked and normalised as an address of the
   service (14a); a link whose path has more than `/s/<identifier>` (a
   `/` at the end, a query), or whose service is not a valid address, is
   `bad-share-argument`. An identifier that starts with `-` is the
   argument, not an option.
2. Find the record with this identifier (and this service, for a link).
   When there is none, stop with `share-unknown`, exit 2:
   `ikarita: this computer did not make the share <id>, so it has no delete key for it. Only the computer that made a share can delete it. It stops by itself on its date.`
3. When the record has `expires` in the past: remove the record and print
   `The share <id> already stopped on <date>. Nothing to delete.`
   (`<date>` as `YYYY-MM-DD`). Exit 0.
4. Send `DELETE <service>/api/v1/shares/<id>` with the header
   `Ikarita-Delete-Token: <token>`, the `User-Agent` of `share`, the same
   time limits and no body.
5. The answer:

| Answer | Record | Message | Exit |
| --- | --- | --- | --- |
| `204` | removed | `Deleted the share <id>. The link no longer opens the map.` | 0 |
| `404` or `410` | removed | `The share <id> no longer exists on the service: it stopped or was deleted.` | 0 |
| `403` | kept | `delete-refused`: `ikarita: the share service refused the delete key of <id>.` | 2 |
| no answer, time-out, other | kept | the messages of `share-network`, `share-timeout` or `share-refused` (each other error of the API, also `429`); an answer that is not one of the API: `share-answer` | 2 |

With `--json`, the result is
`{ "unshare": { "id", "service", "result", "warnings" } }`, where `result`
is `deleted` (`204`), `gone` (`404` or `410`) or `already-stopped` (step
3). An error gives the error object of `10a`.

When the record cannot be written after `204`, `404`, `410` or step 3,
the command still succeeds: the share is gone, and each later write of
the record removes it after its date.

A page that a browser already shows stays on that screen until it is
loaded again.

# Share from the page

The button `Share` of a page of the mode `local` makes the same share in
the browser, after a click and never before (D192). The page that `open`
wrote names its share service (the option `--service` of `open`, the
variable, or the default; [Sharing: the snapshot and the link](/spec/14a-sharing.md))
and its content policy allows requests only to it. The words of the
button and of its message are in
[The position](/spec/12f-page-position-keys.md), "Share, in the mode
local". The steps:

1. The snapshot: the text of the data block of the page, with each
   `\u003c` of the embedding written back as `<` (a `\\` stays), with
   `mode` = `shared` and `start` = the canonical text of the position.
   Only the head of the text changes; the page checks that the head that
   it writes again from the parsed values is the head of the text, else
   it stops with the reason "could not read its map". `made` stays the
   time of `open`: the time of the map that the person sees (D80).
   A page of the local server first asks its server for all ages of the
   descriptions and puts them in the key `ages` (`GET /ages`, D974; [The age
   of a description](/spec/13b-description-age.md)).
2. The lock, with the steps of the tool in
   [Sharing: the lock](/spec/14d-share-lock.md), in WebCrypto: a new key
   of 32 bytes and a new nonce of 12 bytes from `crypto.getRandomValues`,
   raw DEFLATE with `CompressionStream("deflate-raw")`, AES-256-GCM with
   the additional data `IKS1`, and the layout `IKS1` + nonce + ciphertext
   + tag. The compression can differ from the one of the tool; the
   locked bytes open with each unlock. The limits of 32 MiB of plain text
   and of 2 MiB of locked bytes are checked before the request.
3. The delete token and its hash, as in step 5 of `share`.
4. The request of "The request", with the same three headers of the API,
   `--days` 30, `credentials: "omit"`, `cache: "no-store"`,
   `redirect: "error"`, `referrerPolicy: "no-referrer"`, and a time limit
   of 60 seconds. The page sends only the locked bytes and the headers.
   The browser adds `Origin: null` and a preflight; the service answers
   them ([The share service](/spec/14b-share-service.md), "A share from a
   local page").
5. The answer, with the checks of step 7 of `share`.
6. The kept token (D194): in memory, for the button `Delete link` of the
   message, and in `localStorage` under `ikarita.shares`, a JSON list of
   `{ "id", "service", "token", "expires" }`. Never the key, never the
   map. Each write drops the items whose `expires` is past; each read
   keeps only the items with a valid form, because another local file
   can write the same storage. A browser that keeps nothing (a private
   window) does not stop the share: the message says it.
7. The link: `url` + `#k=` + the key + (`&` + the position, when it is not
   empty), copied (12f). The key stays in the memory of the page and in
   the link only.

`Delete link` sends `DELETE /api/v1/shares/<id>` with
`Ikarita-Delete-Token`, as `unshare` does; `204`, `404` and `410` are a
success, and the kept token goes.

The command and the page do not share one record: `share --list` and
`unshare` do not see a share of the page (the page cannot write the
record of the computer), and the page does not see a share of the
command. A share of the page can be deleted from its message, or waits
for its expiry.

# Tests

1. `share` against the local service (`wrangler dev`): the printed link
   opens in a browser, at its position, and the line shows the dates of
   the answer.
2. The request that the local service receives has exactly the headers of
   "The request", and its body is the locked bytes.
3. Each error of the table: with a service that is stopped (`share-network`),
   one that waits 61 seconds (`share-timeout`), an unknown version, more
   locked bytes than the limit, more requests than the limit, and an
   address that answers HTML (`share-answer`).
4. The record: the modes 700 and 600; two `share` at the same time keep
   two records; an expired record is removed at the next write; the delete
   token never appears in the output.
5. `unshare` for each row of its table, and for an identifier that this
   computer did not make.
6. The output in a repository with no commit (line 1, and `-` in the
   commit column of `share --list`), and with a record that cannot be
   written (the warning, no offer of `unshare`, exit 0).
7. A position with an unknown part stops with `bad-position` and the
   local service receives no request.
8. Share from the page, in the three browsers against the local service
   (`tests/browser/specs/send.spec.js`, 12g): no request before the
   click; one `POST` with only locked bytes; the copied link opens the
   map at its position; the kept token; `Delete link`; the fallback with
   the service down.

Where the tests are (step 20): 1 in the browser specs
(`tests/browser/specs/shared.spec.js`: the global setup runs `share` of
the release build against `wrangler dev`, and the service is started
again on the same port); 2 to 7 and privacy test 3 of
[Sharing: the snapshot and the link](/spec/14a-sharing.md) in
`tests/share/` (`cargo test --test share`), with small servers of the
test on `localhost` that record each request (also one that passes it to
the service), answer HTML or a redirect, or never answer; the checks that
need no service (the options, `share --list`, `unshare` where the record
decides, the help) in `tests/commands/share.rs`. No test sends a request
to an address that is not on `localhost`: each run passes `--service`,
and the variable `IKARITA_SHARE_SERVICE` names a port where nothing
listens.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D80 | The steps (3) |
| D83 | The request; The local record |
| D84 | ikarita share; The output |
| D70, D121 | The steps (2) |
| D85 | The steps (1); The local record; ikarita unshare |
| D89 | The steps (3) |
| D192, D194 | ikarita share (the network of the page); Share from the page |

# Related

- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The share service](/spec/14b-share-service.md)
- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [The compared point](/spec/13a-compared-point.md)
