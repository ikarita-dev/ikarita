---
type: Audit
title: "December 2026 audit, 1e: Page size tests"
description: "Verification of the two independent size limits and the old combined limit of the Rust command test."
tags: [ikarita, audit, performance]
---

# F1. Low: the Rust command test still uses the old page limit

## Rule and cause

Finding 1 of the [M3 audit](../2026-12-15-m3-audit.md) showed that
the page had more bytes than its specified limit and that there was no
size test at that time. D330 later set a limit of 465,000 bytes for the
complete page. D338 replaced that limit. The current rules in
[12g](../../spec/12g-page-grounds-tests.md) and the
[decisions](../../decisions.md) give each limit one measure.

- D338: the data and HTML of the file page of `example-fleet` with
  `example-fleet-before` as the compared point have at most 285,000 bytes.
- D336: the style and script together have at most 180,000 bytes in
  each of the three deliveries (`file`, `local` and `shared`).
- D391: the template view has a separate limit of 24,000 bytes and
  is outside the three deliveries.

In `tests/commands/fleet.rs`, the Rust test
`the_page_of_example_fleet_is_at_most_465_kb` still compares the full
file size against 465,000 bytes. The two independent limits imply
that the full file has at most 465,000 bytes. But the combined limit
permits an excess in one measure when the other measure is below its
limit.

## Proof

The audit used the saved public example page and its measurements
from [1a](1a-page.md), for the build of `development` at `50d43b17`.
The original page has 446,729 bytes. Of these, 161,929 bytes are style
and script, and 284,800 bytes are data and HTML.

All values in this table are bytes. The last three columns give the
result of the size comparisons in the tests.

| Sample | Full file | Code | Data and HTML | Rust command (465,000) | Browser code (180,000) | Browser data (285,000) |
| --- | ---: | ---: | ---: | --- | --- | --- |
| Original | 446,729 | 161,929 | 284,800 | Pass | Pass | Pass |
| Data +200 | 446,929 | 161,929 | 285,000 | Pass | Pass | Pass |
| Data +201 | 446,930 | 161,929 | 285,001 | Pass | Pass | Fail |
| Code +18,071 | 464,800 | 180,000 | 284,800 | Pass | Pass | Pass |
| Code +18,072 | 464,801 | 180,001 | 284,800 | Pass | Fail | Pass |

The audit ran these size calculations on the saved file of 1a. To
reproduce the table, use the release build of `development` at
`50d43b17` and run this Node.js sample from the repository root.
The sample makes the page in the same way as the browser tests.

```js
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const assert = require('node:assert/strict');
const { ScratchRepo } = require('./tests/browser/support/repo');

function makePage() {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'ikarita-size-'));
  try {
    const repo = ScratchRepo.withComparedPoint(scratch, 'fleet', 'example-fleet');
    const file = path.join(scratch, 'fleet.html');
    repo.run(['open', '--out', file, '--since', 'HEAD~1']);
    return fs.readFileSync(file, 'utf8');
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}
const page = makePage();

function measure(html) {
  const blocks = [...html.matchAll(/<(script|style)(\s[^>]*)?>([\s\S]*?)<\/\1>/g)];
  const code = blocks.filter(m => !(m[2] || '').includes('application/json'));
  assert.equal(code.length, 3);
  const bytes = code.reduce((sum, m) => sum + Buffer.byteLength(m[3]), 0);
  const total = Buffer.byteLength(html);
  return [total, bytes, total - bytes];
}

assert.deepEqual(measure(page), [446729, 161929, 284800]);
function pad(tag, bytes) {
  assert.match(page, tag);
  return page.replace(tag, m => m + ' '.repeat(bytes));
}
const json = /<script\s[^>]*application\/json[^>]*>/;
for (const html of [
  page, pad(json, 200), pad(json, 201),
  pad(/<style>/, 18071), pad(/<style>/, 18072),
]) {
  const [total, code, data] = measure(html);
  console.log(total, code, data,
    total <= 465000, code <= 180000, data <= 285000);
}
```

The sample adds ASCII spaces to the contents of the JSON block or to
the contents of the style block. It measures each sample in memory
with the byte count and block rule of `tests/browser/specs/size.spec.js`.
The sample changes no fixture and runs no build or browser. It tests
only the size comparisons. For example, it does not update the content
policy hashes of the changed style block.

## Other size tests and repair

The browser test `size.spec.js` already has the independent data and
HTML guard for the fleet file and the code guard for the file and local
pages. It excludes the JSON block from the code count and requires
three code blocks. The Rust view test in
`crates/view/src/modes_tests.rs` checks the code of all three
deliveries with the same 180,000-byte limit. The separate template
view test checks D391. The tests in 1a measured the original build
within all the size limits. Thus the defect is in the Rust command
test, and the two over-limit samples show the difference between its
comparison and the other size comparisons. There is no proof of a
failure of the full CI checks.

Change only the size test in `tests/commands/fleet.rs` to check the
two independent limits on its generated page. Count the contents of
the three inline code blocks in bytes, with no JSON data in that count,
and subtract their sum from the full file size. Require the expected
three blocks so that a change of the page cannot reduce the test to
a different measure. Check the code count against 180,000 bytes and
the data and HTML count against 285,000 bytes. Together these checks
also guarantee the old limit of 465,000 bytes for the complete file.
Update the test name, documentation and failure messages to describe
the two measures. The other size tests stay. This repair makes the
Rust command test agree with D336 and D338 and requires no product code
change.
