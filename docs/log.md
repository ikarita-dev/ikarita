# Log

## 2026-12-16

- The site (D180), after the review: an unknown address outside `/s/` has its own page `no-page` ("This page does not exist", with links to the home page and the guide); the pictures of the map in the guide are close, so the text of a box is at least 11 px; a tab of the home page first fits the live map, because a selected part ends the automatic fit (D171) and the change view then cut the removed part (`14b`, `14e`).
- D180 to D183: the site of the share service. `/`, `/privacy`, `/guide/` with seven pages and the error pages have their own look (dark, DM Sans, from 360 px); D98, D103 and D107 now apply to the pages of a map only. The home page shows the live map of `example-shop` (`/example`): the view of the version with a data block, in a frame. The content policy of the site adds `font-src 'self'`, that of `/` also `frame-src 'self'`, and that of `/example` has `frame-ancestors 'self'`; a shared map keeps `frame-ancestors 'none'`. Two font files with `OFL-1.1`. `tests/browser/pictures/make.js` makes the pictures again; `tests/site.rs` compares the page `Commands` with the help; `site.spec.js` tests the site in three browsers. The report line moved from the home page to the privacy page (`12a`, `14b`, `14e`, `14f`, `16a`, `16b`, `16d`, `18`).
- D171 sharpened: while the picture is at its automatic fit (no wheel, move, `+`, `−` or move to show a box since the last fit), a change of the view and a new size of the window fit again, so the change view shows its removed part after a fit in the structure view; after a move of the reader nothing moves, and `Fit` makes it automatic again (`12b`, `12g`).
- D170 sharpened: in a frame a touch does not make the map active, and a move of one finger never moves the picture, so the page around the frame scrolls; a tap still selects. The move with the pointer no longer fails when the capture of a pointer is refused (`12b`, `12g`).
- D171: the fit of the structure view and the impact view no longer leaves an empty band under the boxes. The cause: the size of the picture holds the room of the parts that only the change view draws (a removed part has a place of its own after the other parts, D92), and the fit used that size in each view. These two views now fit to the size less that room; the places do not change. On `example-shop` with its compared point, in a frame of 1100 × 600, the structure view fits at 85 % and not 74 %. A new test, `fit.spec.js` (`12b`, `12g`).
- D170: in a frame the map takes the wheel only after a click in it, with a border of 2 px in the accent colour while it takes it; a click outside the stage, the loss of the focus of the frame and Escape (as its last step) give the wheel back to the page around it. In the top window nothing changes. Checked: a move of one finger on a map that is not active scrolls the page around it (the page sets no `touch-action`), and the first pointer moves still move the picture a little. Tests in `frame.spec.js` (`12b`, `12f`, `12g`).
- D169: a map in a frame no longer makes the page around it jump to the frame. The causes: the address of home with an empty fragment (`…#`), which Chromium and WebKit answer with a scroll of the page around a frame of the same origin, also for `history.replaceState`; and `scrollIntoView` of the row of the tree, which scrolls each page around a frame. In a frame the address of home has no `#`, and the tree scrolls only the aside. A new browser test serves a page with the map in a frame below the first screen (`frame.spec.js`) (`12d`, `12f`, `12g`).
- D167: the tree of the page follows the folders of the repository. A part of level 1 is under a folder row for each folder above it (`crates/`, `tools/`); the crate or Go module of the root folder is one row with the repository, and the modules of that crate are under its source folder row `src/`; Go packages follow their folders; on each level the rows with rows inside come first. The rows come from `code.path` only: the map data, the boxes, the levels, the path and the position do not change. `js/treerows.js` makes the rows (`treeModel`, tested in Node by `tree-rows.spec.js`); `tree.js` draws them. Two faults that were there before are fixed with it: a double click on a row never opened the part (the first click drew the rows again, so the browser sent no `dblclick`; the page now takes the second click), and a long name in a row was not cut with `…` (the rule `.name` of the bar made it a flex box) (`12c`, `12d`, `12g`).
- D168: the button `Copy position` is `Share position`, with a share icon. In a local page it still copies the position, and its tip says that this is not a link and gives `ikarita share '<position>'` (or `ikarita share` at home); the line `To open this place again` is gone. The help of `open` and `share` names the new word (`10a`, `10c`, `12a`, `12f`, `14e`).
- The workspace is now `0.1.0-alpha.3`, so a build from source does not carry the number of the published alpha, and its map does not claim it (D154, D157). The committed map says `0.1.0-alpha.3`; the README, `crates-io.md`, the view in `share-service/assets/v/0.1.0-alpha.2/` and the site in `share-service/assets/site/` stay at the published `0.1.0-alpha.2` (D84). Nothing is published.
- The home page of the share service names the version in its install command (`cargo install ikarita --locked --version 0.1.0-alpha.2`). Found at the deploy of 0.1.0-alpha.2: `cargo install ikarita` fails while crates.io has only pre-releases. The version is the token `{{VERSION}}`, so each release writes its own (`14e`).
- The owner confirmed D163, D164, D165 and D166, which a lead had decided under delegation.
- The release `0.1.0-alpha.2` is prepared. The check in a fork passed (ticket 21 has the results). `share-service/assets/` holds the view of `0.1.0-alpha.2` and the site (`cargo xtask view`). The README names the new version, drops the marks "alpha.2", and says in "Known limits" that databases outside Cloudflare, outside services and the cron jobs of a server are not on the map yet.
- The text of the known limit of the Rust reader is correct now (audit before the release); the guard did not change. The README, `04a`, `04b` and issue 03 said that a file with about 20 000 match arms or items in one function is not read. In the body of a function the count of the guard also goes back at a `;`, and at a `,` when no mark is open, and only tokens that can make `syn` go deeper add to it (`|`, `if`, `as`, `return`, the operators, ...). Measured with the release build: arms `1 => 2,`, `1 => { x }` and `"a1" => { x }`, arms with a `,`, items `fn g1() {}` and statements are read at 100 000; arms `1 | 7 => { x }` or `-1 => { x }` are read up to 19 994, items `fn g1() -> i32 { 1 }` up to 19 996, and arms `y if y == 1 => { x }` or `1..=2 => { x }` and branches `else if x == 1 { }` up to 6 664. The old numbers were of such forms (one counting token for each arm or item). Issue 03 keeps its old measurements, with the correction under them. D165 has no number, so it does not change. The paragraph of the README on a build from source is wrapped again.
- The release stops when the CI did not pass on the commit of the tag (audit before the release). In `ikarita-dev/ikarita`, the job `prepare` of `release.yml` now requires one run of `ci.yml` for a push of `HEAD` of the checkout (the commit of the tag, also for an annotated tag) with the conclusion `success`; else one `::error::` line says that the CI still runs, did not pass, or has no run, and to run the release again after it passed. There is no wait. In a fork the check prints one notice and passes, because the branch of the check of ticket 21 starts no CI. The check is `.github/release/ci-passed.sh` (`gh api` with the token of the run, only in its step); the job gets `actions: read`. To stay within 350 lines, the check of the tag, the input and the view moved unchanged to `.github/release/check-tag.sh`. The script ran read-only against the API of GitHub: a pass for `05da77a`, a stop for `0b5b083` (its run still ran), `79b752d` (failed) and `6d1b23e` (no run), and a notice for another repository; `actionlint` 1.7.12 with `shellcheck` 0.11.0 passes (`16a`, `16b`, ticket 21).
- The repository has `SECURITY.md` (audit before the release). It says to report a vulnerability privately with the private report of GitHub (the tab Security, "Report a vulnerability"), never in a public issue; what to include; never to put the complete link of a share in a public place, because it holds the key; the scope (the tool, the lock of a share, the share service, the release files); and that only the latest release gets fixes, because ikarita is an alpha. It promises no time, no reward and no email address. The README links to it in "Contribute". The owner turns on the private report on GitHub. No package needs it: the `include` list of `ikarita` does not change, and the README links to it on GitHub (`16a`).
- An older `ikarita` first on the `PATH` no longer prints its usage error at each commit (audit before the release, fixed test first). With 0.1.0-alpha.1 first on the `PATH`, the hook scripts ran its `hook`, got `ikarita: unknown command 'hook'. The commands are map and check. Run "ikarita --help".` (exit 2) two times for each commit, and then ran their own binary. Hook script 5 first runs the silent probe `ikarita help hook` (both streams to `/dev/null`): a tool with `hook` exits 0, alpha.1 exits 2 (measured with a real build of alpha.1; `hook --help` cannot serve, because alpha.1 takes it as the help of the tool and exits 0). The probe needs no repository, writes nothing and takes about 4 ms. Only a tool that passes the probe runs the hook, else the binary that wrote the script runs it; the standard error of the hook is not redirected, so its lines still show. With only the older tool, `pre-commit` and `pre-merge-commit` still run it, so its usage error shows one time for each commit. A script of an earlier version (also hook script 4) is written again. The line of `hooks-missing` for a hook manager is not changed: it has no binary to fall back on, so the usage error is its only sign of an older tool (`10a`, `11b`).
- `cargo xtask view --check <version>` now also checks `share-service/assets/site/` (audit before the release, fixed test first). It compared only `v/<version>/`, so with `assets/site/` deleted, or with a source in `share-service/site/` changed after the view was written, it passed, and the job `prepare` of the release trusted it: a release could deploy a service with an old home page and old error pages, or with none. The check now compares each file that the task writes into `site/` with `assets/site/`: a missing file, other bytes and an extra file are findings in the form of those of the view; a missing folder `site/` or `v/<version>/` gives findings, not a read error. In `release.yml`, the step "Check the service" of the job `service` also compares `site/site.css` and `site/site.js` byte for byte with `assets/site/` and checks that `/` answers `200`, in the same loop of tries. New unit tests of the task: the good case, a missing folder, a changed source, an extra file. `actionlint` with `shellcheck` passes (`16a`, `16b`).
- The snapshot no longer holds the names of files that the map does not name (audit before the release, fixed test first). `codeLinks.notCommitted` held each path of the `git status` call of "Now", also each untracked file: an untracked `hr/salary-of-jane.xlsx` was in the page of `open`, `open --out` and `share`, and 60,000 untracked files of a `node_modules` that is not ignored made the page grow from 135 KB to 4.4 MB. Now the list holds only a path of that call (both paths of a rename) that is also the path of a place of the map of now: the code of a part, an entry point, a page, a place of a relation or a place of `notLookedFor`. `uncommitted` and the page script do not change. New tests: an untracked file that the map does not name is nowhere in the page of `open --out`; a changed file that only a relation or only an entry point names stays in the list; each kind of place, in a unit test (`12e`, step 5; `14a`, "What a snapshot must never hold", 7).
- The flaky job `service` is fixed at its cause: in 2 of the last 4 runs on `development`, a start of `wrangler dev` failed with `Address already in use` (the port of `--port`, and once the socket `direct:1:default`, which is the inspector proxy of wrangler on the port of `--inspector-port`), and the test waited 90 seconds. The test bound port 0, released it and gave the number to wrangler; between the release and the bind of `workerd`, a service of another test thread could take it. Now each start gives `--port 0 --inspector-port 0`, so `workerd` binds each socket to a free port in the same call, and the test reads the port from the line `Ready on http://127.0.0.1:<port>` of the log; every other socket of wrangler and Miniflare already had the port 0. A start now fails at once when wrangler stops or reports `Address already in use`; for the second, the test starts the service again (at most three starts), and the failure gives the log of each start. The preparation of the files moved to `tests/share/prepared.rs`. A new lint of clippy in `tests/share/unshare.rs` (`cloned_ref_to_slice_refs`) is fixed (`16b`).
- The CI has the job `msrv` of `16b`, which was missing: `rustup toolchain install 1.89 --profile minimal`, then `cargo +1.89 build --locked --package ikarita` on Linux x86-64, pinned and with the permissions of the other jobs. The build passes with Rust 1.89.0, so `rust-version = "1.89"` holds for the published crates; the share service is not built there. `actionlint` with `shellcheck` passes.
- Step 21, the release (built; the check in a fork waits for the owner, so ticket 21 is `claimed`): `.github/workflows/release.yml` runs the steps 4 to 9 of `16b` on a tag `v<version>`, or by hand on a tag with the input `service`. The jobs: `prepare` (the tag is the version of the workspace, the input is `https://<host>`, `cargo xtask view --check`), `build` (the four targets on native runners, the Linux ones with musl and static, each a release build with `IKARITA_RELEASE_VERSION` and its smoke test on a git copy of `example-shop`: `--version`, `map --dry-run --json` names `ci-job-written`, `map --dry-run`), `seal` (`SHA256SUMS` and one build provenance attestation whose subjects are the four archives), `service` (`npx wrangler deploy` with `--domain` from the input and `REPORT_ADDRESS` from the environment, then the four files of the view byte for byte and `200` for each older view), `crates` (Trusted Publishing with `rust-lang/crates-io-auth-action` v1.0.6, the ten crates in order, a version that the sparse index lists is skipped; in a fork, `cargo publish --workspace --dry-run --locked`) and `binaries` (the GitHub Release). Each job has only its own permissions; only `service` and `crates` use the environment `release`, so the owner approves two times. `16b` has a new section "The workflow file" with these rules. The README has the new sections Binaries, How it works, The share service with Host your own service, and Contribute; the install line still names `0.1.0-alpha.1`. `cargo publish --workspace --dry-run --locked` passes with cargo 1.90.0, the minimum for `--workspace` (1.89 refuses it as unstable). `actionlint` with `shellcheck` passes.
- The lead decided D166 on 2026-12-16, under the delegation of the owner: at step 20 the root certificates come from `rustls-native-certs` 0.8, not `rustls-platform-verifier` (its `wasm32` dependency `webpki-root-certs` has `CDLA-Permissive-2.0`); the `ring` provider of rustls stays, with its deprecation warning allowed only in `src/sharing/client.rs`, reviewed at each update of rustls; `commit` in the snapshot is `{ id }` (D162), and the row of `open` in `10d` now says so.
- Step 20, `share` and `unshare`: `ikarita share [position]` makes the snapshot with the code of `open` (`mode` `shared`), locks it, sends it with a new delete token (only its SHA-256 leaves the computer), records the token in `shares.json` (folder 700, file 600, a lock and a rename; a damaged record stops `share` before any request), and prints the link with the key and the position after `#`; `share --list` and `unshare <link or identifier>` need no repository. The HTTP client is `ureq` 3.6 (MIT OR Apache-2.0) with `rustls` 0.23 and its `ring` provider, and `rustls-native-certs` 0.8 (Apache-2.0 OR ISC OR MIT) for the root certificates of the system; `rustls-platform-verifier`, which `14c` named, brings on `wasm32` the crate `webpki-root-certs` (CDLA-Permissive-2.0), which `cargo deny` refuses. `tests/share/` has 14 new tests against `wrangler dev` (the exact request, privacy test 3 of `14a`, each error of the table, the record, each row of `unshare`); `tests/commands/share.rs` checks what needs no service; the browser setup runs `share` of the release build and `shared.spec.js` opens its printed link at its position. No test sends a request outside `localhost`. Milestone M4 is complete (`14a`, `14c`, `10d`, `16b`, `16d`).
- Three leftovers. The README, "Known limits", no longer names the memory of issues 01 and 02, which D163 closed: it now says that the parse child has no memory limit on macOS and gives its memory back when it ends, and that over the budget of 10,000 paths of one Rust file the map does not show all its relations and says so. `docs/index.md` lists the five issues under "Issues", each with its text of now; all are closed. The warning `map-file-case` is fixed test first: on a disk that keeps the letter case, `Readme.md` in the index with no `README.md` on the disk gave the warning for one run, and `map` did not delete `Readme.md`. An alias now also needs one entry on the disk (device and inode; with neither on the disk, a disk that ignores the case), as a gitlink in step 1 of `09a` (D165); a hard link under another case stays a stale file. Its test ran on a case-sensitive APFS disk image (`10b`, step 5).
- The lead decided D165 on 2026-12-16, under the delegation of the owner: issue 03 (a very large flat function is refused) is accepted as a known limit, in the README and in `04a`; issue 04 (a submodule at `Docs` in another letter case) is fixed. Both issues are closed.
- Issue 04 is fixed test first (D165). On a disk that ignores the letter case, a submodule at `Docs`, `DOCS`, `Docs/Ikarita` or inside `DOCS/IKARITA/`, checked out or not, also with its folder deleted, now stops `map` with `map-folder-blocked`, and the message names its path in the index; before, `map` wrote the map into the empty folder of a submodule that was not checked out. The tool asks git for each gitlink at `docs` or below it in any letter case (`git ls-files -z --stage -- :(top,literal,icase)docs`, with no global pathspec magic) and compares each with the map folders by the entry on the disk (device and inode), not by the bytes (`09a`, step 1). On a disk that keeps the letter case, a submodule at `Docs` does not block a map at `docs`; its test ran on a case-sensitive APFS disk image.
- Step 19, the share service: one Worker in Rust on Cloudflare Workers with R2 (`worker` 0.9.0 and `worker-build` 0.9.0, Apache-2.0; `wrangler` 4.173.1, MIT OR Apache-2.0, pinned in `share-service/package-lock.json`), with the routes, the limits, the safety rules and the headers of `14b` and `14f`, and the shared page of `14e`. The code is written against one seam, so its unit tests run natively (24 tests); `tests/share.rs` runs the tests of `14b` and `14f` against `wrangler dev` in local mode, with no account (6 tests); the new browser spec `shared.spec.js` runs the tests of `14e` against the real service in Chromium, Firefox and WebKit. The view of the service is four files with no inline code; the joined script of the view starts a shared page when it has no data block. `cargo xtask view <version> [--out <folder>]` and `--check`. The CI has the jobs `service` and `view`. New rules where the specs were silent: the token `{{REPORT}}` of the home page, the native unit tests, `getrandom` 0.4 with no `rustflags`, the messages of the API, `Allow` on `405`, `Cross-Origin-Embedder-Policy` (WebKit writes a console note without it), the sweep page by page (`14b`, `14e`, `14f`, `16a`, `16b`, `16d`). Privacy test 3 of `14a` is left for step 20.
- The lead decided D164 on 2026-12-15, under the delegation of the owner: the share service keeps the `worker` crate; `deny.toml` ignores RUSTSEC-2026-0543 (`chrono` is unmaintained) with its reason, and a `[bans]` rule denies `chrono` except through `worker` (`16d`).

## 2026-12-15

- The flaky browser test "the ground and the tree are kept in localStorage" is fixed at its cause; the page did not change. In Chromium a click wrote both keys, and a reload at once sometimes read the store of the browser before the write: after the reload both keys were missing and the page was on ink (reproduced 2 times in 120 runs with 24 workers; the keys were in the page before the reload). The test now checks each step on its own: a click writes `ikarita.ground` and `ikarita.tree`, and a page load with these keys (written by an init script before the first script of the page) starts on paper with the tree hidden, also after a reload. 1350 runs of the three tests of `localStorage` with 24 workers passed. No other test reloads after a write to `localStorage` (`12g`).
- The place checks are exact, and stricter (verification of the audit of M2, the three minor gaps; fixed test first, the three counter-examples of the report failed before as unit tests): a route may not enter any box, also one of its own two ends, except at its end points; each straight part of a path is clipped to each box and each curve is split until each piece is clearly outside or inside, instead of 24 samples on each part (also for the words of a mark); a line to the next box has its start within the height of `from` and its arrow within the height of `to`. Each level of both examples, with and without the compared map, still passes, so the router had no hidden defect (`08b`).
- The text of `hooks-missing` for the pre-commit framework now runs there (verification of the audit of M2, the new major point of finding 3; fixed test first). The framework splits `entry` into words and runs no shell, so the line in `entry: |` stopped each commit with `Executable 'if' not found` (D73). The warning now gives, for `.pre-commit-config.yaml`, one item of `repos:` in YAML flow style for the event: `entry: sh -c` with the line as its one argument in `args`, `language: system`, `pass_filenames: false`, `always_run: true`, `verbose: true` and `stages: [<event>]`; `check` takes only that exact item, so the older item warns again. The line no longer holds `'` (its echo uses double quotes), and the line of `post-commit` and `post-merge` prints no line of a missing tool, so a commit through a hook manager prints it one time, as hook script 4. New tests run the text of the warning in the real pre-commit framework and the real lefthook (a commit, a commit with no tool, a true merge); the CI job `test` on Linux x86-64 installs pre-commit 4.7.0. Known limit: after `git commit <paths>` with the `post-commit` hook of the framework, the index keeps the old map until the next commit (`10d`, `11b`, `11c`, `15`, `16b`, the README).
- A verification of the repairs of the audit of M2 is recorded in `docs/audit/2026-12-15-m2-verification.md`, at `f75eb68`: findings 9, 10, 11, 12, 18, 19 and 22 are repaired; finding 3 is partly repaired, with a new major point (the line of `hooks-missing` for the pre-commit framework cannot run there, and each commit failed); the place checks have three new minor gaps (a route through its own end box, a box between two samples, a Right line not tied to its boxes in y).
- Step 18, the lock: `ikarita-share` has the layout `IKS1` and, with its feature `lock`, the lock of `14d` (raw DEFLATE with `flate2` 1.1.11, AES-256-GCM with `aes-gcm` 0.11.1, the key and the nonce from `getrandom` 0.4.4, the key in a link with `base64` 0.23.1; the limits of 32 MiB and 2 MiB before any encryption; all licences in the list of `16d`). The view has one `unlock` function in `js/unlock.js` (Web Crypto, `DecompressionStream("deflate-raw")` with a stop at 32 MiB, one error `wrong-key`), and the test page of the lock (`crates/view/test-page/lock.html`, not in the package). The test vector of `14d` is in `crates/share/testdata/lock-vector.json`, read by the Rust tests and by the new browser spec `lock.spec.js`; it passes in Rust, Chromium, Firefox and WebKit, as does the snapshot of example-fleet that the tool locked. Firefox writes a warning about the order of microtasks for each stream that a page makes; the lock spec allows only that message, only in Firefox (`16b`). Check 6 of the automatic check of the page now also clicks `Fit` with the small card and checks that no box is under the card or the line of facts (`12g`); the page passed it with no change. `share` and `unshare` are not wired (`14d`, `16a`, `16b`, `16d`).
- Step 22: the parse in a child process (D156, D163). The Rust and Go readers parse their files in the parse child, the tool itself started again with `__parse-child <reader>` (`03e`): a pipe protocol with a first line of version 1, one JSON line for each request and reply, a child that ends after 1,000,000 tokens of work so that the system takes its memory back, 60 seconds for each file of a request, and on Linux an address space of 4 GiB; macOS has no memory limit that the tool can set (measured: `setrlimit` gives `EINVAL`). When a child stops, it is started again one time; a second stop or the time limit makes only the files of the request refused, and the map goes on; the Go reader finds the files of a package that stop a child, one at a time. The stack of 1 GiB stays, in the child (`04b`). A budget of 10,000 paths for each Rust file, with the new entry `Rust files with paths over the limit of the map` (issue 02, option 3; `04c`, `04d`); the code of a test module is no longer collected. Eight hostile Rust files now need 730 MB at the peak instead of 4,053 MB, eight files of 300,000 paths 538 MB instead of 2,758 MB, and eight hostile Go files 758 MB instead of 2,905 MB; the time of normal repositories does not change, and their maps are the same (ticket 22). Issues 01 and 02 are closed (`03a`, `03e`, `04b`, `04c`, `04d`, `05a`, `16c`, `16d`).
- The lead decided D163 on 2026-12-15, under the delegation of the owner: the parse in a child process is step 22, after step 18 and before step 19; option 3 of issue 02 (a budget of paths for each file, with an entry in the map, and the child process as the last safety); a stop of a child loses only its files.
- Step 17 is resolved: the job `browser` passed in the CI at 04b5a2f on Linux, so each check of ticket 17 passes; the checks that need sharing are left for M4 (16b). Milestone M3 is complete.
- The job `browser` (the last check of step 17): `tests/browser/` runs Playwright 1.66.0 (pinned in `package-lock.json`) in Chromium, Firefox and WebKit on pages that a global setup makes with the release build (`open --out` on scratch copies of example-shop and example-fleet, each with its `-before` example as the compared point). It runs the automatic check of `12g` (each level and view, the impact selections, ink and paper, 1440 × 900 and 1280 × 800: errors, console, requests, the content policy, overlaps, cut texts, contrast, the card, the address and a reload), the impact marks against `expected/impact.json`, the size and the speed (Chromium), a table of positions, the start position, Back and Forward, Copy position in the modes file and local, the zoom kept when the note changes, the keys of Escape, the tree and Tab, the card, the links to the code, the page of an error, and the privacy tests 1, 2 and 4 of `14a`. The CI has the job `browser` (`16b`). Page defects found and fixed test first: the paper tokens also applied to the button `paper` of the switch on ink (contrast 2.2; now on `:root[data-ground="paper"]`); the chosen ground on paper had a contrast of 4.24 (the paper `--accent-strong` is now `#1854a8`, 4.62); the button `<n> inside ›` and, in Chromium, the SVG of the map were stops of Tab; the page of an error left the SVG of the map shown (`hidden` of an SVG element). Left for M4: privacy test 3, `14d` and `14e` (`12b`, `12c`, `12f`, `12g`, `16b`).
- The small card no longer covers part of the picture after a fit (fixed test first). With the small card, each fit (`Fit`, a new level, the first layout, a new size of the window) puts the complete level in the free width at the left of the card, for each level; before, a large level kept the full width, and on example-fleet about one and a half columns of boxes were under the card. Opening, closing or changing the card never changes the zoom: the page only moves the picture by the smallest amount that shows the selected box at the left of the card, also up or down. A box that gets the focus of the keyboard comes into the same free area, never under the card or the line of facts. The fit also keeps the level above the line of facts at the bottom of the stage (on example-fleet at 1040 × 700 the lowest box was under it). In a narrow window a large level can fit below 25 %; then `−` keeps the scale (`12b`, `12e`, `12g`).
- The docs wave of the audit of M2 (findings 19, 21 and the docs part of 11). The removal of the hooks by hand is documented in the README and in `11b` ("Removing the hooks"): delete the four scripts, move each `before-ikarita/<event>` back, `git config --local --remove-section merge.ikarita`; the next `map`, `check` or `open` installs them again, and no setting of the tool stops this (19). The line of a missing tool now comes only from `pre-commit` and `pre-merge-commit`, so a commit or a merge prints it one time (hook script 4; fixed test first, the unit test of the script and the test of a commit and a merge with no tool failed before) (19). The help of `hook`, the README and the skill say how to undo a merge or a pick that ikarita replaced: `ORIG_HEAD` after a merge, or `HEAD@{2}` right after it, never `HEAD@{1}`; `11e` has the note (11). The README describes `development`: the hooks, the replacement, the CI job file, the merge driver, `skill` and `open`, all in 0.1.0-alpha.2, which is not published; the install command still names 0.1.0-alpha.1 (21) (`10c`, `10d`, `11b`, `11e`, `15`).
- The snapshot no longer holds a key that the page never reads, and the limits of the page are set again (D162): the page of example-fleet is at most 450 KB and the style and the script at most 150 KB (`12g`). Left out: `files`, `span`, the `place` and `lastLine` of a text of a description, the `pattern` of an entry point and of a page (in `now` and in the removed parts), `behind` of a line of a level, `open`, `rowCount` and `row` of the places, `tool` and `commit.date`; `snapshot` is now 2 (`14a`, "The map data in the snapshot"). The page of example-fleet is 381,397 bytes (26,205 bytes less data); the committer date of `HEAD` is no longer read. The comments of the code stay.
- The owner decided D162 on 2026-12-15.
- Slice 17c of step 17: the interactive page has the tree of parts (marks of the view, keys, the mark between a row and a box), the path and the button Parts (`12d`); the card of a part with what it does, its age, tags, entry points and pages, the links to the code, and uses and used by with how each was found and the indirect counts, made from the lines of the level (`12e`); and the position in the address, Copy position, the history of the browser and the keys (`12f`). The page starts at `start` of the snapshot when the address has no `#` (audit of M3, finding 4). The snapshot has `codeLinks` and `commit.date` (the committer date of `HEAD`); the three new git calls are in `crates/git/src/history/links.rs`, and only a GitHub address of origin in one of three forms gives links. New rules where the specs were silent are in `12d`, `12e`, `12f` and `14a`. The page of example-fleet was then 407,602 bytes, over the limit of 400 KB of `12g` (the style and the script 118 KB, the data 286 KB), and the slice stopped for a decision (D162).
- The tests no longer depend on an `ikarita` that is installed on the computer; the product did not change. With 0.1.0-alpha.1 in `~/.cargo/bin`, tests that mean "no `ikarita` on the `PATH`" ran it and got its usage error. A new test helper gives the `PATH` of the process with each folder that holds an `ikarita` replaced by a folder of links to its other entries (so `cargo` and `git` stay); the harness, the `PATH` of the freshness tests and the two tests that used the real `PATH` use it. The freshness, commands and history suites now pass with a fake alpha.1 first on the `PATH`, and two failed before (`16b`).
- The page of `open` is fixed test first (audit of M3, findings 1, 3 and 6). Finding 1: the snapshot is compact JSON and holds no neighbours (the page makes them from the lines of the level with the walk of the impact view); a line of `levels[].data` has no ends of its own (it matches the line of `places.lines` at the same position), and its direct relation and the relations behind it are indexes in `now.relations` (the owner approved these two last cuts). The page of `example-fleet` went from 1,113 KB to 358 KB, and a new test keeps it at most 400 KB. Finding 3: only a new size of the window (or the first layout) fits the picture again; when the note shows or goes away, the zoom stays and the picture stays at its place. Finding 6: the local page has a content policy in a `<meta>`, with no outside source and the SHA-256 of each of its inline blocks, calculated when the page is made (`14a`, `07b`, `12a`, `12b`, `12e`, `12g`, `14b`, `16a`, `16d`).
- Audit of M3, finding 2, finding 5 and the new minor point of M2, fixed test first. The CI job for git 2.31 now runs the tests of step 16 (`--test history`); they pass with git 2.31.8 (2). The default rule of the compared point finds the newest look at an ancestor of `HEAD` with at most three git calls, whatever the number of looks (`rev-list --no-walk --ignore-missing`, `merge-base --octopus --all`, `rev-list HEAD --not <bases>`), with the same result as one `merge-base --is-ancestor` for each look; a test with 200 looks counts the calls (5). An older `ikarita` first on the `PATH` (0.1.0-alpha.1, with no `hook` and no `merge-driver`) no longer stops the map at a commit or makes a conflict at a merge: the hook script (hook script 3) runs the binary that wrote it when the tool of the `PATH` does not exit 0, and the driver command takes only exit 0 or 1 of a tool as a result and else goes to the binary of the setting, then to `git merge-file`; the driver value of an earlier version is written again (`10a`, `11b`, `11d`, `13a`).
- Audit of M3 so far (step 16, slices 17a and 17b) and verification of the repairs of the audit of M2, from `dddfa11` to `513693a`: two major findings (the page is over its size limit with no test of it; the CI job for git 2.31 does not run the tests of step 16), four minor findings in M3 and one new minor point in M2. The audit repaired nothing.
- A line no longer ends under the word of a mark (fixed test first): the words of a mark and the word `description not updated` are now inside the box, in its text, so no line or arrow head is ever under them; a new check of the places tests it on each example (`12b`, `12c`). The button `<n> inside ›` keeps its sign in the change and impact views.
- The merge setting of the map folder is fixed test first (audit of M2, findings 4, 5 and 20). The keys `merge.ikarita.*` are now set exactly when the four hooks call ikarita, also when `core.hooksPath` or a hook manager holds the hooks and the person added the lines (4), and never when no script could be written; the keys that a version of ikarita set are removed when the hooks no longer call it, with the new line `merge-driver-removed` (20). The driver is now a command: `ikarita merge-driver` keeps the current version only of a map file (by its header) and gives each other file the normal merge of `git merge-file`, so a change to a foreign file in `docs/ikarita/` is never lost at a merge; with no `ikarita` the command runs `git merge-file` itself (5). The attribute file does not change (`09a`, `10a`, `11b`, `11d`, `16a`).
- The CI of `development` is green again; the product did not change. With git 2.31, the test of the setting of the person wrote SSH signing settings that git before 2.34 rejects, and each later git call failed; it now writes them only with git 2.34 or later and an `ssh-keygen` that can sign. A test on Linux sometimes failed with "text file busy": a program that another test thread started held the new copy of the binary open for writing; each executable that a test writes (fake programs, hook scripts, copies of the binary) is now written by `cp`, another process (`16b`).
- Slice 17b of step 17: the interactive page has the view tabs (Structure, Change, Impact). The change view draws the marks of the change data on the boxes and the lines (new, changed, changed inside, removed, may be affected, description not updated; the removed parts and lines; a sign on each new and removed line) and the summary in the note with the words of the compared point; the impact view runs the walk of `07d` in the page, with the same marks as `expected/impact.json`; the button `Legend` shows the legend panel. New rules where the spec was silent: the details of the drawing (`12c`) and a note longer than its line goes on a second line (`12a`).
- A build from source no longer writes a version that crates.io does not have (audit of M2, finding 6, fixed test first; D161). The build script of the package marks a release build: the folder of the package has `Cargo.toml.orig`, which cargo writes into each package, or `IKARITA_RELEASE_VERSION` is the version (the release workflow, step 5). A build from source writes no CI job file (`ci-job-not-written` with the reason), never raises the version of a map (`map` prints the new note `version-kept`, and `check` does not report `map-older`), and gives a new map its version with `+source`. The first release build on a map with that mark adopts it: the map gets the plain version, and the CI job file is written as at the first map, only when no file has its path; the hook writes it untracked, for the person to commit. `tool-older` names the version without its build part and says when a build from source made the map. `cargo xtask mark` fails for a tracked `Cargo.toml.orig` outside `testdata/` (`10b`, `10d`, `11b`, `11c`, `16a`, `16b`, the crate README).
- The lead decided D161 on 2026-12-15, under the delegation of the owner: option A of finding 6 of the audit of M2, with the adoption by the first release build.
- Slice 17a of step 17: `ikarita open` writes the one interactive page (HTML, style, script and snapshot inline; no network) in the cache folder of the user, or to `--out`, records the look and opens the browser. The page shows the map of each level in the structure view on both grounds: the bar, the title, the line of facts, the size controls, the boxes and lines from the places of the tool, opening a level, home and Escape. The change view, the impact view, the card, the tree, the path and the position follow in 17b and 17c. New rule: with `CI=true` no browser starts (`10c`).
- Audit of M2, finding 12, fixed: the two tests that make a read-only folder and expect `write-failed` (`map` and `skill`) now return with a note when the user can still write there (root), as the other tests of this kind do; the test `write_failed` of the messages prints the same note.
- Audit of M2, finding 22, fixed test first: the skill no longer says "Do what it says" of a line `ikarita:`; it names the start of each line after a commit that an agent may act on and its repair, and tells it to run no other command that a line gives, because a file name can hold any text; the line for a hook manager goes in a YAML file as a block scalar. A new test shows that a file name with a line break and `ikarita: run rm -rf` stays inside the one line `foreign-file` (`15`, `10d`, `10e`).
- The installation of the hooks next to a hook manager is fixed test first (audit of M2, findings 3, 13, 14, 15, 16 and 18). The script of the pre-commit framework, of lefthook or of husky 4 in `.git/hooks`, known only by an exact marker, is never moved: the tool writes nothing for that event and warns `hooks-missing` with the configuration file of the manager, and a script of a manager that an earlier version kept moves to `<event>.<n>` (3). One installation runs at a time, under a lock in the git folder (13). The check reads each hook and configuration file with the shared bounded read, so a FIFO makes no wait (14); a comment is not the line, and the local and the other files of lefthook count (15). The line of `hooks-missing` now prints `hook-no-tool` when `ikarita` is not on the `PATH`, and only a line with that guard counts; like hook script 2, it gives the tool no standard input (16). The scripts name the entry of the `PATH` that is the running binary, and a script for another binary that still exists is not written again (18) (`11a`, `11b`, `11c`, `10d`).
- An end-to-end test of the replacement with the hooks of `ikarita map`, SSH signing and `log.showSignature=true`: a signed merge and a signed cherry-pick are replaced with the same author, committer and key, and the reflog names the undo; it fails on the code before the fix (audit of M2, findings 1 and 11; `11e`).
- The replacement of a commit is fixed test first (audit of M2, findings 1, 7, 8 and 11), and its rules move from `11a` to the new `11e`. The author and the committer come from the commit object, never from `git log`, and `git reflog` gets `--no-show-signature`, so `log.showSignature` no longer writes signature text into the author, and a signed cherry-pick or revert is replaced again (1). The new commit copies the committer name, e-mail and date of the old one (D160, 8), and the tool checks that it differs only in its tree and its signature; else it replaces nothing and prints `commit-not-replaced` (for example for a name that is not UTF-8). An OpenPGP commit is signed again with the key of its signature; an SSH commit signed with a key that is not the default key, an X.509 signature or a signature that cannot be read is not replaced (7). The reflog message names the replaced commit and the commit to reset to for an undo (11) (`10d`, `11a`, `11e`).
- The owner decided D160 on 2026-12-15: a replaced commit copies the committer of the commit that it replaces (option B of finding 8 of the audit of M2).
- Audit of M2, findings 2 and 17, fixed test first: in `post-commit` and `post-merge` the hook script now runs ikarita before the kept hook, so a note or a push of the kept hook is of the replaced commit; `pre-commit` and `pre-merge-commit` keep the kept hook first. `IKARITA_HOOK_RUNNING` now holds the folder of the hook and the event, so a kept hook that commits in another repository still gets the hook of ikarita there, and the guard against a loop stays (hook script 2; `11a`, `11b`, `11c`).
- Audit of M2, finding 9, fixed test first: when a step on the real index fails after the replacement of a commit, the hook prints the new warning `index-not-updated`, which says that the commit has the map and names the repair `git reset -q -- docs/ikarita`; a final period of the message of git is removed before the template adds its own (`10d`, `11a`).
- Audit of M2, finding 10, fixed test first: a raise of the version in the hook changes the line `IKARITA_VERSION` in the blob of the CI job file in the index, and never runs `git add` on it, so an unstaged edit of that file stays unstaged; `post-commit` gives the real index the raised file after a commit of paths (`11a`, `11c`).
- Step 16 is built test first: the looks, the compared point (after a commit, a merge and a rebase, and `--since`), the map of a commit from its exported tree with its cache, an old tree that cannot be read, and the age of each description, as the module `history` that `ikarita open` will call (step 17). The new git calls are additions to `ikarita-git`; each path is literal, and no git setting of the person changes the output that the tool reads (`13a`, `13b`). The rules where the spec was silent are in `13a` and `13b`.
- The audit of M2 is recorded in `docs/audit/2026-12-15-m2-audit.md`: one blocker, five major and sixteen minor findings at commit `dddfa11`, each with its proof and a proposal for the fix. The blocker: with `log.showSignature`, the replacement of a signed commit writes a wrong author (`11a`).
- The workspace is now `0.1.0-alpha.2`, so a build from source does not carry the number of the published alpha, and its map does not claim it (D154, D157). The committed map says `0.1.0-alpha.2`; the install command still names `0.1.0-alpha.1`. Nothing is published.
- The CI of `development` is green again after M2; the product did not change. A test of the replacement of `HEAD` ran git with no identity and passed only where the user of the computer has a name; its calls now get the fixed author and committer of 16b. Each isolated test environment sets `user.useConfigOnly=true`, so a test that runs git with no identity fails on each computer, and new tests show that the replacement uses the identity of `git -c`, or of the variables, that git gives the hook, and that with no identity git makes no commit to replace. Two tests failed with git 2.31: the global file of `core.hooksPath` is now `$HOME/.gitconfig` (git before 2.32 ignores `GIT_CONFIG_GLOBAL`), and the fake gpg writes a status line before `SIG_CREATED`, as the real gpg (`16b`).

## 2026-12-14

- The defects and limits that stay open after the audit of M1 are now issues in `/issues/`: the parse in a child process (D156) and the paths of a hostile file for M4, a very large flat function and a submodule at `Docs` in another letter case for M5; the missing test of `root-not-utf8` on macOS is closed with no work. The build map and the tickets 19 and 21 name them.
- Two leftover defects of M1 are fixed test first. The map folder in another git repository: a submodule (checked out or not) or a nested repository at `docs`, at `docs/ikarita` or inside `docs/ikarita/` stops `map` with `map-folder-blocked` before any write and any delete, with two new texts; `check` gives its result, as for a symbolic link there; the walks of the map folder never enter `.git`, so `map` no longer removes the empty folders of a nested repository (D71) (`09a`, `10b`, `10d`, `10e`).
- A version line that the tool cannot read is no longer written over: a header line has the key when it holds the text `x-ikarita-version` anywhere, ASCII letters compared without case, so a flow mapping, a complex key or upper case gives `version-unreadable`; a key with YAML escapes is out of scope (`10b`, `10d`, `10e`).
- The owner decided D156: the memory of the tool on macOS with a hostile repository is a known limit for now, and the readers parse in a child process before the share service is built (M4). It is in "Not yet specified" of the build map.
- The test of the walk of nested inline modules failed at random on one CI runner: it compared two measured times. It now counts the reads of items of the walk, which test builds only count, and fails if four times the levels cost more than five times the reads (the quadratic copy gave 16 times); the test of the doubling chain of path files counts the reads too, in place of a limit of one second. The other tests with a time limit keep a fixed limit far above the measured time.
- Three more defects of the verification of the audit are fixed test first: a version key that the tool cannot read exactly stops `map` and `check` with the new code `version-unreadable`, which names the line as written and its repair, in place of `tool-older` (`10b`, `10d`, `11a`, `11c`); a path from `cargo` that the file list spells in the same way keeps that spelling, so a folder with a decomposed `é` on macOS is mapped (`04a`); the test of an installed channel uses the active toolchain of rustup, as on CI.
- The verification of the audit fixes of M1 found one incomplete fix and five small defects; each is fixed test first: a package under a workspace needs the fixed error of `cargo` that names it and a kept workspace (`04a`); the warning `map-folder-ignored` never stops `map` or `check` (`10d`); a relative `GIT_INDEX_FILE` is read from the top of the working folder (`10a`); the detail lines of `cargo` name the path from the root (`03e`); a candidate that `cargo` names at another path gives an entry (`04a`, `04d`); `toolchain-missing`, `root-not-utf8` and a strict version key (`10b`, `10d`).
- The audit of M1 (`docs/audit/2026-12-13-m1-audit.md`, four critical,
  four major and ten minor findings) is fixed, each finding test first, with
  five rounds of review. The main changes: the guard before the Rust parse
  is a count that goes down only at `;`, at `,` and at the end of a group,
  with one rule for each character of a joined punctuation, a limit of
  20 000 in each build, and a differential test against the depth of `syn`
  as its gate (`04b`); Rust modules deeper than 64 levels are not parts;
  Rust and Go files have a limit of 2 000 000 tokens; `cargo metadata` runs
  in `/`, with the channel of a toolchain file of the tree only (`03e`,
  `04a`); a root path with a line break, relative `GIT_*` paths, a backslash
  in a folder name, a map file under other letter case, CR LF in the README,
  control characters in messages, a Wrangler or Go file that cannot be read,
  and a map folder that git ignores each have their rule (`02a`, `02d`,
  `03a`, `06a`, `10a`, `10b`, `10d`); the help lists only the commands that
  the binary has; the crate README describes the alpha.
- The second round of the audit of M1, the readers: the patterns of a Rust
  crate and of a Go package get one syntax tree at a time, and the kept
  trees stay within 250 000 tokens (`04b`, `05a`); each `::` of a `use`
  item counts in the guard; a file that a limit refuses has the entry
  `files too large or too deeply nested to read` (`02b`, `03a`, `04b`,
  `04d`, `05a`, `05c`); at an item level the guard count goes back to 0 at
  the end of an item; the walk of nested inline modules is linear.
- The third round of the audit of M1, the guard: a `{}` group right after
  the `!` of a macro call ends no item and opens no item level, so a type
  macro in the header of a function (`fn f() -> m!{} where impl A: B {
  … }`) cannot make its body an item level; the differential test has
  type macros in each type position of a header (`04b`).
- The memory of the readers, reworked after measurement on macOS: the
  Rust patterns take a small summary of each file while the walk holds
  its tree, so they keep no syntax tree and each file is parsed one time;
  the Go patterns share at most two sweeps, the first while the reader
  reads the files, and keep trees up to 1 000 000 tokens; the texts that
  `proc_macro2` keeps of each parsed file are forgotten; the code of a
  scope keeps each path one time (`04b`, `04d`, `05a`, `05c`).
- Milestone M2 (steps 14 and 15) starts on the branch
  `feat/m2-freshness-skill`. The owner postponed the trial of the software
  factory, so M2 uses the method of M1.
- Step 14, freshness, is built test first on `feat/step-14-freshness`: the hook scripts and their installation by the first `ikarita map`, the repair in each clone, the warning `hooks-missing` at each run for `core.hooksPath` (D121), the merge setting, the CI job file, `ikarita hook <event>` with `--json`, the replacement of a merge commit and of one cherry-pick or one revert (D120), the repair of a conflict by `map` (D122), and the export of a tree in `ikarita-git`. 57 tests with real git; the rules that the spec did not give are in `10c`, `11a`, `11b`, `11c` and `13a`; after the decision of the lead, the repair of the index after `git commit <paths>` compares with a temporary index of `HEAD`, so a new page is repaired too (`11a`).
- The review of step 14 found six defects, each fixed test first: a stale record of a merge replaced a fast-forward (now `post-merge` also needs `HEAD@{1}` and no `Fast-forward`, and the other events delete a stale record); a hooks folder that is a symbolic link was written through; a kept hook moves to `before-ikarita/<event>`, so a dispatcher still sees its name, and an older kept hook moves to `<event>.<n>`, never deleted; a commit with a `mergetag` (or any other header that `commit-tree` drops) is not replaced; the export compares real paths; the repair after `git commit <paths>` ignores an untracked file; `tool-older` is one line for each commit (`11a`, `11b`, `13a`).
- The re-review of step 14: a kept link to another event's hook now names the kept copy, so a dispatcher linked as several hooks still works; the stale merge record is deleted also where ikarita is not used; two kept links compare by their text (a broken link too); a failed write of the script moves the kept hook back; `git merge --no-verify` with an old record of the same merge is a known case in `11a` (the map is right).
- Step 15, the skill, is built test first: the text of `15` inside the binary, `ikarita skill` with its targets, `--dir`, `--print` and `--json`, and the note `skill-outdated` of `map`. The rules where the spec was silent (the value of `--dir`, a relative `HOME`, an unreadable `SKILL.md`, when the note comes) are in `10c`.
- The review of step 15 found three safety defects of `skill` and of the note of `map`, now fixed test first: a hostile header (an alias bomb, a deep nesting) is a foreign file, the read opens a `SKILL.md` one time with no follow and no wait and reads at most 64 KiB (`libc`, a new row of `16d`), and a new skill takes its path by a hard link, so a file that comes in between is never replaced (`15`).
- The second review of step 15: a new skill on a file system with no hard links (exFAT) is made with `O_EXCL`; a socket at `SKILL.md` is `refused`; one shared read of a small regular file in `ikarita-exec` (with `rustix`, no `libc`) serves a toolchain file and a `SKILL.md`; the depth limit of a header is tested at 64 and 65; a lost write during an update is a known limit (`15`, `16d`).
- The owner decided D157 when the first publish on crates.io was
  prepared: a version of the tool can have a pre-release part and a
  build part (SemVer 2.0), and the tool orders versions by SemVer 2.0
  §11. The first publish is `0.1.0-alpha.1`.
- When the map version has a pre-release part, the repair of
  `tool-older` gives
  `cargo install ikarita --locked --version <map version>`, because
  `cargo install` with no `--version` never installs a pre-release
  (`10d`). The coverage of the decisions has D156 and D157 (`18`).
- After the review of the first publish: a numeric identifier of a
  pre-release has no limit of size, and only the three numbers of the
  core fit in 64 bits (`11c`); the package of `ikarita` has no
  `tests/`; the crate README names the limit of a map of a build of
  0.1.0 from source.
- The owner decided D158 and D159. D158: the release publishes to
  crates.io with Trusted Publishing, a short-lived token from GitHub
  OIDC, and no stored secret (`16b`). D159: the page of the crate on
  crates.io is `crates-io.md`, `README.md` without its front matter;
  the new check `cargo xtask readme` keeps the two files the same, and
  `cargo xtask readme --write` writes it (`16a`, `16b`).
- The owner approved milestone M2 (steps 14 and 15: freshness and the
  skill), which is now in `development`. The first publish of
  `0.1.0-alpha.1` is the commit `b58da75` (M1 only), after a delta audit
  of `821cbe7..b58da75`.

## 2026-12-13

- Added the four research notes of the design to `research/`, from the
  branches `research/existing-tools`, `research/rust-extraction`,
  `research/go-extraction` and `research/interactive-view-tools`, with no
  change to their text, and linked them from the index.
- Added three decisions to [What does the map look like?](/wayfinder/tickets/14-what-does-the-map-look-like.md)
  after one more round of the prototype: the card can become large; each
  page has the same bar, aside and stage; a click on "ikarita" goes home
  (D102–D104).
- Started the spec on the branch `docs/spec`. The owner decided the two
  open items of the map: the shape of the spec (several files in
  `docs/spec/`, D105) and the cut for v0 (the entry-point patterns, the
  things after v0, the platforms and the installation, D106–D108). The
  automatic open applies only at the start and at home, which solves a
  disagreement between D42 and D104 (D109). The committed map has one page
  for each part (D110). The glossary has the new meaning of "home".
- Second round of the spec session. The owner decided the rules that the
  tickets left for the spec: the interface types Worker and Desktop
  (D111), the description of a Go module (D112), the order of the items in
  the page of a part (D113), one limit for each Mermaid picture, which
  changes D100 (D114), the colours of the marks and the strength of a line
  (D115), the name of a data store (D116), the description of a crate
  (D117) and a module written inside a file (D118). The glossary has the
  two new interface types.
- The owner gave a rule for the code of ikarita: no file has more than
  350 lines, with an exception up to 600 lines only when it is clearly the
  best for the code (D119).
- A worker tested the hooks with real runs of git. The owner decided three
  points: at a local merge, a cherry-pick or a revert the hook replaces the
  commit that git just made with the same commit plus the map (D120); when
  a repository uses its own folder of hooks, the tool writes no hook there
  and warns at each run until the hooks call it (D121); one case still
  gives a conflict in the map folder, and the repair is `ikarita map` and a
  commit (D122).
- Drafted the spec of ikarita v0 in `docs/spec/` (63 files, status
  draft): the overview and the words, the model, the reader boundary and
  the example repositories, the readers of Rust, Go and Wrangler, the core,
  the places, the committed map, the commands, freshness, the interactive
  page, the change view, sharing and the share service, the skill, the
  repository with the build order, and after v0. Workers verified the
  behaviour of `cargo`, `go`, git, Mermaid, Cloudflare and the browsers by
  real runs or current documents. A check of the whole spec follows.
- Three workers checked the whole spec: each decision is covered
  (`18-coverage.md`), the words agree with the glossary, and an agent can
  build from the spec alone. Three more workers applied the 80 findings.
- The owner confirmed all rules that the lead proposed while the spec was
  drafted (D123–D155), and three new words of the glossary: top part,
  point and level of now.
- The owner confirmed the content of the brief, the decisions, the
  glossary, the map and the answers of the tickets. Each of these files
  now has `verified` with `human:adusingi`. The map notes how the record
  shows who made a file. The spec gets the same record when the owner
  accepts it.
- Drafted the [build map](/build/map.md) with 21 tickets in
  `build/tickets/`, one for each step of the build order. The build has
  five milestones, and the owner approves each milestone one time.
- Milestone M1 of the build (steps 1–13) is complete on the branch
  `feat/m1-map-and-check`: the readers of Rust, Go and Wrangler, the core,
  the levels, the change, the places and the pages, and the commands
  `ikarita map` and `ikarita check`. Each step was reviewed by the lead
  and by review workers before its merge. The map of this repository is
  in `docs/ikarita/` (D151). The design map notes that the research notes
  are now in `docs/research/`.
- Copies of published crates (completes D35): `04a` takes a `Cargo.toml`
  that `cargo package` wrote (the line `# THIS FILE IS AUTOMATICALLY
  GENERATED BY CARGO` in its first comment block, or a `Cargo.toml.orig`
  beside it) out of the candidates, with the entry `copies of published
  crates`; `04c`, `04d`, `02b`, `03a` and `03d` (the example
  `rust-package-copies`) follow.
- Added the report of the audit of milestone M1 at commit `8773adf`:
  [Audit of milestone M1](/audit/2026-12-13-m1-audit.md). It has four
  critical, four major and ten minor findings. No finding is repaired
  yet.

## 2026-12-12

- Resolved the grilling ticket [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md):
  the description of a part is its doc comment in the code; no text from a
  language model goes directly into the map in v0 (D52–D54). Notes are on
  tickets 10, 11, 13 and 14. Ticket 10 is now unblocked.
- Resolved the grilling ticket [What form does the tool take?](/wayfinder/tickets/11-what-form-does-the-tool-take.md):
  one command-line tool in Rust and one small skill inside it; the commands
  `map`, `check`, `open` and `skill`; `open` writes one page with no server
  (D55–D61). Notes are on tickets 10, 12, 13, 14 and 15. Ticket 15 is now
  unblocked. The owner's idea for freshness (update the map at each commit)
  is a note on ticket 10.
- The owner chose the name of the product: **ikarita**, the Kinyarwanda word
  for "map" (D62). It replaces the working name "archiframe". The files of
  this bundle now use the new name; the earlier lines of this log keep the
  old name. The GitHub organisation will be `ikarita-dev`. Nothing
  is registered yet.
- The owner made the GitHub organisation `ikarita-dev`. The repository is
  public at `github.com/ikarita-dev/ikarita`, with the branches `main` and
  `development`.
- Resolved the grilling ticket [Which licence?](/wayfinder/tickets/12-which-licence.md):
  the double licence `MIT OR Apache-2.0`; the map of a repository belongs to
  its owner; no agreement to sign for a contributor (D63–D65). The files
  `LICENSE-MIT`, `LICENSE-APACHE` and `README.md` are new. Notes are on
  tickets 13, 14 and 15.
- Resolved the grilling ticket [How is freshness enforced?](/wayfinder/tickets/10-how-is-freshness-enforced.md):
  the map is committed in `docs/ikarita/`; a git hook updates it at each
  commit, which was the owner's idea; a check in CI is the guard; the
  committed map depends only on the code (D66–D73). Notes are on tickets
  13, 14 and 15.
- The format of this bundle was checked against the specification: the
  dates of this log are now in the order "newest first", and the index is a
  list. The README links to the home of the Open Knowledge Format.
- Migrated this bundle from OKF v0.1 to OKF v0.3: `generated` replaces
  `timestamp`; the tickets use `x-wayfinder-type`, `x-wayfinder-status` and
  `x-wayfinder-blocked-by`; the prior-art file is `deprecated` with
  `superseded_by`; the index declares the version, a title, a description
  and the licence.
- Resolved the grilling ticket [How does a contributor add a language?](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md):
  a language is one reader inside the one binary; a reader gives facts only;
  each reader comes with example repositories; a pattern is the small unit
  of contribution (D74–D79). A note is on ticket 14.
- Resolved the grilling ticket [How is a view shared with a team?](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md):
  a shared link opens a fixed snapshot at a position; the share service
  stores only locked map data and cannot read it; a link stops after 30
  days by default; the links are under `ikarita.dev`; the private link for
  a company team is after v0 (D80–D90). A note is on ticket 14. Ticket 14
  is now the last open ticket.
- The owner registered the domain `ikarita.dev` (D88), at the registrar
  Cloudflare. The registration ends on 2027-12-12 unless it is renewed.
- Resolved the prototype ticket [What does the map look like?](/wayfinder/tickets/14-what-does-the-map-look-like.md):
  ikarita draws the interactive page itself; a tree of parts, a path and
  the open part on top show where the reader is; two grounds, ink and
  paper; in the committed map a level has the list of its parts by row
  (D91–D101). The prototype is on a local research branch, and the owner
  keeps it to compare it with the product. All tickets
  of the map are now resolved. The next step is the spec.

## 2026-12-11

- Bundle created. The owner and the agent reached a shared understanding of the
  problem and the goal; it is recorded in [Brief](/brief.md).
- Recorded the decisions confirmed so far in [Decisions](/decisions.md).
- Parked the questions from grilling round 3 in an open-questions file (later replaced by the Wayfinder map).
- Listed known existing tools, unverified, in [Prior art](/prior-art.md).
- Added to [Brief](/brief.md): the owner's apps expose MCP, UTCP, REST and CLI
  interfaces; the owner's agent-to-agent direction, as context only.
- The owner fixed the first languages: Rust and Go, with plain HTML, vanilla
  JavaScript and CSS front ends (D17). Rails and Next.js are not a target for now.
- The owner confirmed: no manual setup (D18), readers are people who read less
  and less code (D19), and archiframe keeps improving (D20). O11 is closed; O12
  is new.
- The owner simplified D19: the reader is a developer. O12 is closed, because
  a developer reads code words.
- The owner fixed the readers: a developer in v0 (D19); after v0, also people
  who know software but do not code daily (D21).
- Created the [Wayfinder map](/wayfinder/map.md) with 14 tickets. The open
  questions file was removed: each question is now a ticket or a line in the
  map's "Not yet specified".
- Started the four research tickets (01–04).
- The owner set the roles: the lead agent acts as CTO and advises; worker
  agents run on Opus 5.5 at medium effort. The four research agents were
  restarted with that setting.
- Resolved the research ticket [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md).
- Resolved the research ticket [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md).
- Resolved the research ticket [What do existing tools already do?](/wayfinder/tickets/01-what-do-existing-tools-already-do.md). [Prior art](/prior-art.md) is now superseded by its answer.
- Resolved the research ticket [Which tools can draw an interactive architecture view?](/wayfinder/tickets/04-which-tools-can-draw-an-interactive-architecture-view.md). All four research tickets are resolved.
- The owner added a requirement: the interactive view is shareable with a team
  by a web link (D22). New ticket:
  [How is a view shared with a team?](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md).
- The owner confirmed: sharing in v0 is a read-only link (D23).
- Charting is complete. Merged the charting branch into `development`.
- Resolved the grilling ticket [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md):
  a new core with its own model and its own views, on the cheap and exact
  extraction layer only (D24–D27). The owner's picture of the problem shows
  impact in two directions and a database as a part; both are recorded as
  notes on [What does impact mean?](/wayfinder/tickets/08-what-does-impact-mean.md).
- The owner showed an example of the result wanted later: a sequence view
  with numbered steps, groups and a shape for each kind of part. The owner
  confirmed: each part and relation links to the code in v0 (D28); the flow
  view is a goal after v0 (D29). Notes are on tickets 06, 07 and 14.
- The owner said that "archiframe" is a working name and can change (D30).
- Resolved the grilling ticket [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md):
  the map is a tree of parts; parts in v0 are crates, Rust modules, Go
  modules, Go packages and Wrangler data stores; groups are not in v0
  (D31–D37). Created the [Glossary](/glossary.md). A first list of the parts
  after v0 is on the ticket.
- The owner sharpened D31: a Go package stays in a flat list and shows its
  short path inside the Go module, not its package name.
- Resolved the grilling ticket [Which views does v0 show?](/wayfinder/tickets/07-which-views-does-v0-show.md):
  three views of one map (structure, change, impact); the markdown has the
  structure view and the neighbours of each part; each part with parts
  inside has its own picture; a selected part shows a card (D38–D44). Notes
  are on tickets 08, 14 and 15.
- The owner confirmed the definition of a group: a set of parts with a name
  that is not in the code. Groups stay out of v0 (D37).
- Resolved the grilling ticket [What does impact mean?](/wayfinder/tickets/08-what-does-impact-mean.md):
  one relation, "A uses B"; two directions, direct and indirect; solid and
  dashed lines; the change view marks the parts that "may be affected"
  (D45–D51). The prototype ticket 14 is now unblocked.
