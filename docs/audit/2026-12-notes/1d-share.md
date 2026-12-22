---
type: Audit
title: "December 2026 audit, 1d: Sharing and service controls"
description: "Results of the existing lock, sharing and local service checks of ikarita 0.1.0-alpha.16."
tags: [ikarita, audit, controls, sharing]
---

# Scope

The base is `development` at `50d43b17` (0.1.0-alpha.16). The checks
follow the [plan of 1a](1a-control-plan.md), on Linux x86-64 on
2026-12-23. The rules are in
[14a](../../spec/14a-sharing.md), [14b](../../spec/14b-share-service.md),
[14c](../../spec/14c-share-commands.md), [14d](../../spec/14d-share-lock.md),
[14e](../../spec/14e-shared-page.md) and
[14f](../../spec/14f-share-service-safety.md). A person who shares the
map with a team must give the reader the same map and position as the
source, with the specified control of the data and the life of the link.

# Test runs

These commands use the existing native tests, local HTTP servers and
local Workers runtime (`wrangler dev` with a local bucket). The two
crate runs and the CLI integration run use the debug test build. The
service integration tests build the Worker with `worker-build --release`
and generate the view in a temporary folder. The preparatory release
build of the Worker also passed before this item.

| Command | Pass | Fail | Ignore |
| --- | ---: | ---: | ---: |
| `cargo test --locked -p ikarita-share --features lock` | 16 | 0 | 0 |
| `cargo test --locked -p ikarita-share-service` | 33 | 0 | 0 |
| `cargo test --locked --test share` | 22 | 0 | 0 |

These three runs give 71 passed tests, with no failures or ignored
tests. The integration run took 105.63 seconds. The share crate also
ran a doc-test harness with no tests. The share
integration build gives one warning for an unused import `OTHER_VERSION`
in `tests/share/api.rs`.

Other results come from the runs of [1b](1b-readers.md) and
[1c](1c-page.md). These counts are part of the earlier runs.

| Command | Checks of this item | Pass | Fail |
| --- | --- | ---: | ---: |
| `cargo test --locked -p ikarita --lib -- --nocapture` | `sharing::` | 15 | 0 |
| `cargo test --locked --test commands -- --nocapture` | `commands::share` and `commands::open_snapshot` | 5 | 0 |

The common browser run of `npx playwright test --workers=2` in
`tests/browser/` uses the release build of the CLI and local fixtures.
The following test counts are subsets of that one run. The configuration
has zero retries.

| File (`tests/browser/specs/`) | Page-file | Chromium | Firefox | WebKit |
| --- | ---: | ---: | ---: | ---: |
| `lock.spec.js` | | 9 | 9 | 9 |
| `send.spec.js` | | 6 | 5 | 5 |
| `shared.spec.js` | | 26 | 26 | 26 |
| `template.spec.js` (D349, served Share only) | | 1 | 1 | 1 |
| `privacy.spec.js` | 7 | | | |

These results count 131 passed tests, no failures and two skips. The
real clipboard test runs in Chromium. The test suite skips it in
Firefox and WebKit, where the other clipboard tests use a stand-in.
The 131 passes are included in the browser totals of 1c.

# The lock and the link

The lock uses raw DEFLATE and AES-256-GCM with the layout `IKS1` (D83,
D142). The ten `lock_tests` tests of `ikarita-share` check the exact
bytes of the vector of 14d, key text, raw compression, unlock, separate
keys and nonces in two runs, and the refusal of changed bytes, a wrong
key and a short item. They check plain data at 32 MiB and at one byte
more, and locked data at 2 MiB and at one byte more. The native unlock
also refuses a decompression to more than 32 MiB.

The nine lock tests in each browser check the same vector, unlock of the
CLI snapshot of `example-fleet`, key text and changed data. They check
the decompression at 32 MiB and one byte more, and the feature check
when the browser has no DecompressionStream.
The browser lock gives the same bytes for the vector
and its lock of the real snapshot opens with both the browser unlock
and the CLI unlock. Two browser locks give different keys and nonces.
The six other tests of `ikarita-share` check the forms of the API values.

The URL has the identifier in its path, and the key and position in its
fragment (D83). The browser processes the fragment on the client and
omits it from the resource request.
[MDN URI fragment](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Fragment).
The tests of `shared.spec.js` check the position and dates of a link made
by the CLI, the preservation of the key when the reader moves, the full
link in Share position, the messages for a link that cannot open, and
the rendered map. The tests open shares of each earlier view from
alpha.2 to alpha.15 in all three browsers. The snapshot fields and the
omission of unrelated system and git data are checked by the snapshot
and privacy tests. See 1c for the page policy and code link checks.

# The CLI and the records

The share integration tests of `share_link.rs` check that the CLI sends
one POST with the seven specified headers and the locked data. The
stored bytes are the bytes sent. The key in the link opens them to the
same snapshot as `open --out`, except `made` and `mode`. The response
and record have the selected service and expiry. The delete token is
saved locally, with its hash in the request, and the token is absent
from the output. These tests also check the output of `share --list`,
a repository with no commits, and the warning when the record cannot
be written.

The 15 shared library tests include the tests of the address selection
and normal form, reply checks, proxy exclusion rules, token and hash
format, and record writes. The record tests check modes `0700` and
`0600`, concurrent writes, removal of stopped shares, order by date,
and the preservation of a damaged record. The three tests in
`tests/commands/share.rs` check options, list and unshare without the
network. The share integration tests of `share_errors.rs` and
`unshare.rs` check service failures, size and position checks before
send, concurrent shares, deletion and the conditions that keep or
remove a record after a delete request.

The browser tests of `send.spec.js` check the absence of requests before
Share, a POST with locked bytes, the delete token record without the key,
opening the copied link at its position, deletion and clipboard or
service failures. The file delivery sends nothing. The served page uses
the local server for Share (D349). The served Share test observes a
request to the local server and no direct request to the share service.

# The local service

The 33 native tests use the stand-in for the runtime and bucket. The
checks of the same rules in the local Worker are in `tests/share/`.

| Control | Existing tests |
| --- | --- |
| Store and return the locked bytes, with the five specified metadata fields and only the hash of the delete token. Validate the API inputs in order. Check token matches and distinct identifiers for two shares. | `api_tests.rs`, `sender::tests`, `api.rs` |
| Apply the 2 MiB size limit and rate limits. The native stand-in checks the exact sixth-post refusal, sender keys and the shared limit. The local runtime checks an approximate limit (one or more refusals in 20 requests). | `api_tests.rs`, `sender::tests`, `api.rs` |
| Use the time of the service, return stopped shares and delete them. The scheduled handler removes the expired objects, keeps the others and stops at 40 bucket calls. | `pages_tests.rs`, `time::tests`, `expiry.rs` |
| Apply the CORS rules of D193 to the two write routes when `LOCAL_PAGES` is `on`, including the headers of errors. Preflight does not count against the limit. With `off`, there are no CORS headers. Reads do not get CORS headers. | `cors_tests.rs`, `cors.rs` |
| Give the versioned files and the specified response headers, with no cookies. The local integration test uses the current view and a second copy of that view with a different version. The browser tests use the real earlier views. | `pages_tests.rs`, `site_tests.rs`, `pages.rs`, `shared.spec.js` |
| Write no log of a successful request and remove the identifier from the tested bucket failure log. The privacy page uses the specified report line of the configuration. | `api_tests.rs`, `pages_tests.rs`, `site_tests.rs`, `pages.rs` |

The configuration in `share-service/wrangler.toml` sets the limits of
D142, the scheduled trigger and `observability.enabled = false`. The
expiry test starts the Worker again with a time offset of one day and
the same local bucket. The read and delete of expired shares give 410,
and the scheduled handler removes the expired object and keeps a live
one.

# Limits of the checks

- The lock tests give evidence of format, interoperability, size limits
  and behavior for the given data. The quality of the random source and
  strength of the primitives are outside these checks. The key and
  nonce difference checks use two runs. The browser boundary tests
  exercise the decompression limit. The exact locked size boundary
  is tested in the native crate.
- The design gives access to each person with the complete link. The
  reader trusts the service that gives the view (14f). A lost local
  delete record leaves expiry to stop the link (D85). A page file of
  `open --out` contains the snapshot in plain text (D82). The private
  link is a later feature (D90).
- The runtime's rate limits are approximate and count by location. The
  tests of CORS check the HTTP rules. `Origin: null` is an accepted
  condition of the local file page and gives the service no proof of
  the sender's identity (14f).
- Real TLS and proxy connections, macOS file handling, and a manual run
  in Safari are outside this run. The local runtime cannot simulate
  every provider failure. Native tests use the stand-in for bucket
  failures. The lifecycle rule of the deployed R2 bucket and the logs
  of the hosting provider are outside this local run.
- The checks use public examples and local test services. The live
  service, deployment and release are outside this item. Dependency
  and workflow checks belong to the separate supply chain item of 1d.

No product code or test changed. These are the results of the existing
control tests, with the scope and limits above.
