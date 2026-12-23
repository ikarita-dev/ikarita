---
type: Audit
title: "December 2026 audit, 1e: Start of the browser test service"
description: "Evidence of the known intermittent failure of the browser setup and a proposed test repair."
tags: [ikarita, audit, tests]
---

# F2. Low: the browser setup can fail to start wrangler dev

## Proof and status

The [CI job of December 21 JST (December 20 UTC)](https://github.com/ikarita-dev/ikarita/actions/runs/50651205142/job/156292941251)
failed during the global setup of the browser tests. The log gives
`Address already in use` for the socket `direct:1:default`. The error
comes from `start` at `tests/browser/support/service.js:90`, on the
first call at line 155. The earlier service test entry in the
[project log](../../log.md) identifies this socket as the inspector
proxy of Wrangler. The CI log does not identify the other process. The [log](../../log.md) of that day records the
failure, the successful second run and the proposed repair. The
[handoff](../../handoff.md) also lists this open item.

The recent browser run of this audit passed. The cause is still in
`development` at `50d43b17` and in the audit branch. This is a defect
of the local test setup. It can stop the job before the page checks
run and consume the 90-second limit for one failed start. Severity is low.
The audit of this item used the earlier CI failure and a code review.
It made no new start of the service.

## Cause

In `tests/browser/support/service.js:54–63`, `freePort` asks the system
for a free port and closes its socket. At lines 68–72, `start` gives
wrangler such a port for its inspector on every start and for its HTTP
server on the first start. The system can give a port to another socket
between the close and the start of wrangler. The second start also
needs the HTTP port of the first service, which has stopped.

[16b](../../spec/16b-tests-release.md), "The share service", describes
this same problem for the Rust tests and how they avoid it.
`tests/share/service.rs:128–223` passes `--port 0 --inspector-port 0`
so that the system selects each port when workerd opens the socket.
It reads the HTTP port from the line `Ready on http://127.0.0.1:<port>`
of the log and checks the response of `/site/site.css`.

## Proposed repair and regression test

Pass `--inspector-port 0` on both starts of the browser service. Also
pass `--port 0` on the first start. As in the Rust tests, read the
nonzero HTTP port from the ready line of that start, then wait for
`/site/site.css` to answer with `200`. Keep a separate log for each
start. Stop the process group and give the log on failure, including
when the child exits or reports `Address already in use`. Keep the
90-second limit and do not add retries.

Keep the HTTP port from the first start for the second start, as
[14c](../../spec/14c-share-commands.md), "Tests", requires. This small
repair covers the reported inspector port race on both starts and the
first HTTP port selection race. A short interval for another socket to take the
HTTP port between the two starts remains. To remove that interval as
well, a local forwarding listener could keep the same local port open
while each Worker selects its own ports. This would need a separate
process or thread because `ScratchRepo.run` uses `spawnSync`, and would
have to preserve the request origin that the real service uses in the
answer (`share-service/src/api.rs`). The CLI checks this origin in
`src/sharing/answer.rs`. The smaller repair needs no forwarding code.

For a regression test, record the arguments of the two calls to spawn
in a local test of the setup with a stand-in for wrangler. Give the
first start a known HTTP port in its ready line. Check that the
inspector argument is `0` on both calls, the HTTP argument is `0` on
the first call and the HTTP argument on the second call is the port
from the first ready line. The old setup fails these checks on each
run. Also check that the same state folder goes to both calls and
that `TEST_NOW_OFFSET` is `0` and `172800` respectively.

Keep the actual CLI text and JSON links from the first start. In
`tests/browser/specs/shared.spec.js:128–148` the text link has the
service origin, and the JSON link opens at its position with its
expiry date. The snapshot was made before the service stored it, at
offset 0. The real service must continue to give `410` for the
one-day shares and `500` for the removed view on the second start,
as [14e](../../spec/14e-shared-page.md), "Tests", requires. The picture
script (`tests/browser/pictures/make.js:274–285`) also opens a link
from the first start after the second start. Keep these checks and
run the browser tests in all three engines after the repair. The
repair and the regression test are proposed work.
