---
type: Spec
title: "ikarita v0 spec — the repository of ikarita: the libraries"
description: "Specifies the libraries of the tool and of the share service, the licences that deny.toml allows, the content of deny.toml, and the rule for a new library."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T07:26:19+09:00" }
---

This file is the fourth of four files on the repository of ikarita. It
specifies the libraries that the tool and the share service use, the
licences that the repository allows, and the file `deny.toml`.

The crates of ikarita are in
[The repository of ikarita](/spec/16a-repository.md). The job of CI that
runs `cargo deny` is in
[The tests and the release](/spec/16b-tests-release.md).

# The allowed licences

The repository allows exactly these licences, for each library of the
tool, of the readers and of the service:

`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`,
`Unicode-3.0`, `Unicode-DFS-2016`.

[The reader boundary](/spec/03a-reader-boundary.md) gives the same list
for a library of a reader. An expression with `OR` is allowed when one
of its licences is in the list; an expression with `AND` is allowed when
each of its licences is in the list.

**One exception, only for font files of the site (D181):** `OFL-1.1`, for
`dm-sans.woff2` and `inconsolata.woff2` in `share-service/site/fonts/`.
Both come from Fontsource 5.3.1 (`@fontsource-variable/dm-sans` and
`@fontsource-variable/inconsolata`: Latin, the weight axis). The licence
text of each font is next to it (`OFL-dm-sans.txt`,
`OFL-inconsolata.txt`), and the site serves it at `/site/fonts/`. The
fonts are in no published crate and in no page of a map. `OFL-1.1` is not
in `deny.toml`: `cargo deny` reads only the libraries, so a library with
this licence still fails.

# deny.toml

`deny.toml` at the root of the repository has these rules:

- `[licenses] allow` is exactly the list of "The allowed licences".
  Each other licence fails.
- `[sources]`: only the registry crates.io; no git source and no other
  registry (`unknown-registry = "deny"`, `unknown-git = "deny"`).
- `[advisories]`: each library with an advisory of the RustSec database
  fails: a security advisory, an unmaintained crate or an unsound crate
  (the defaults of `cargo deny`). A yanked version is a warning. One
  advisory is ignored, with its reason (D164): RUSTSEC-2026-0543, `chrono`
  is unmaintained. Each version of the `worker` crate depends on `chrono`;
  the service never calls it. The ignore is reviewed at each update of
  `worker`.
- `[bans]`: `chrono` is denied except through `worker` (`deny = [{ crate
  = "chrono", wrappers = ["worker"] }]`), so the ignore above can never
  cover a new use of `chrono` (D164). A scratch dependency on `chrono` from
  another crate makes the check fail (`bans FAILED`).
- The check covers each crate of the workspace, also the service and
  `xtask`. Because the root `Cargo.toml` is also a package, CI runs
  `cargo deny --workspace check`; without `--workspace`, the check covers
  only the package `ikarita` and its libraries.

# The libraries

The libraries of the tool and of the service. Each has a licence of the
list of "The allowed licences". The
licence of the version in `Cargo.lock` counts.

| Library | Crate of ikarita | Work | Licence |
| --- | --- | --- | --- |
| `serde`, `serde_json` | model, readers, ikarita, service | the JSON of `cargo`, `go`, the map data, the cache, the record, the messages of the parse child (`03e`; the Rust reader turns on the feature `unbounded_depth` of `serde_json`, because the guard bounds the depth) | `MIT OR Apache-2.0` |
| `syn`, `proc-macro2` | reader-rust | Rust files | `MIT OR Apache-2.0` |
| `toml_edit` | reader-rust, reader-wrangler, reader-js | TOML with the line of each key | `MIT OR Apache-2.0` |
| `tree-sitter` 0.26 (with `tree-sitter-language` 0.1.7), `tree-sitter-go` 0.25 | reader-go, reader-js | Go files; 0.27 of `tree-sitter` and 0.1.8 of `tree-sitter-language` need Rust 1.90, and the minimum is 1.89 (`16a`) | `MIT` |
| `tree-sitter-typescript` 0.23.2, `tree-sitter-javascript` 0.25.0 (from `0.1.0-alpha.5`) | reader-js | TypeScript, TSX and JavaScript files; both need only `tree-sitter-language` 0.1; about 3.3 MB more in the binary (`19a`, D229) | `MIT` |
| `tree-sitter-ruby` 0.23.1 (from `0.1.0-alpha.13`) | reader-ruby | Ruby files (`27a`) | `MIT` |
| `tree-sitter-php` 0.25.2 (from `0.1.0-alpha.20`) | reader-php | PHP files; its tables are 1.09 MB of the binary (`31a`, D557) | `MIT` |
| `tree-sitter-python` 0.25.0 (from the Python reader) | reader-python | Python files; its tables are 0.50 MB of the binary (`32e`, D628) | `MIT` |
| `sha2` | core, share, view, service, exec, ikarita | the hash of a file, a page name, the delete token, the hashes of the content policy of the local page (`12g`) | `MIT OR Apache-2.0` |
| `hmac` 0.13 | ikarita | the code of each kept file (`13a`, D1103), with its comparison in constant time | `MIT OR Apache-2.0` |
| `flate2` 1.1 (back end `miniz_oxide`) | share (`lock`), ikarita | raw DEFLATE; the kept replies (`03e`) | `MIT OR Apache-2.0` |
| `aes-gcm` 0.11 (features `aes`, `alloc` only) | share (`lock`) | AES-256-GCM | `Apache-2.0 OR MIT` |
| `getrandom` | share, ikarita, service (`wasm_js`) | the key, the nonce, the token, the identifier, temporary names; in 0.4 the feature `wasm_js` alone selects the random source of the Workers runtime on `wasm32-unknown-unknown`, with no `rustflags` (the README and the CHANGELOG of 0.4.4) | `MIT OR Apache-2.0` |
| `base64` 0.23 | share (`lock`; later also without it), service | base64url | `MIT OR Apache-2.0` |
| `ureq` 3.6, `rustls` 0.23 (provider `ring`), `rustls-native-certs` 0.8 | ikarita | the HTTP client of `share` and `unshare`, with the root certificates of the system; not `rustls-platform-verifier`, whose `wasm32` dependency `webpki-root-certs` has `CDLA-Permissive-2.0` (step 20, `14c`, D166). The `ring` provider stays, with its deprecation warning allowed only in `tls` of `src/sharing/client.rs`, because `aws-lc-rs` needs a large C build; reviewed at each update of rustls (D166) | `ureq`: `MIT OR Apache-2.0`; `rustls`, `rustls-native-certs`: `Apache-2.0 OR ISC OR MIT`; `ring`: `Apache-2.0 AND ISC`; what they bring has `MIT OR Apache-2.0` or a choice with it, except `rustls-webpki` and `untrusted` (`ISC`), `subtle` (`BSD-3-Clause`) and, on Windows only, `schannel` (`MIT`) |
| `rustix` (features `process`, `event`, `fs`) | exec | the process group of a run and its kill (`03e`); `poll` on the pipes, so that no thread waits after a run; the read of a small regular file with no follow and no wait (a toolchain file, a `SKILL.md` of `15`); the memory limit of the parse child on Linux (`setrlimit`, `03e`) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| `signal-hook` | ikarita | the cleanup on `SIGINT`, `SIGTERM` and `SIGHUP` | `MIT OR Apache-2.0` |
| `yaml-rust2` | ikarita | the header of a `SKILL.md` that is there (`15`), with its event parser | `MIT OR Apache-2.0` |
| `pulldown-cmark` 0.13 (no default features: no writer of HTML, no command line) | ikarita | the events of a Markdown file for the text of a file (`34a`, D812). It brings `unicase` (`MIT OR Apache-2.0`); `bitflags` and `memchr` were there before. The rules of CommonMark do not fit in a small file | `MIT` |
| `worker` 0.9.0, `worker-build` 0.9.0 | service | the Worker (`worker-build` is a tool that CI installs with `cargo install worker-build --version 0.9.0 --locked`; it is not in `Cargo.lock`). `worker` always brings `chrono` (D164) | `Apache-2.0` |

- The Wrangler reader parses JSON and JSONC with its own code (comments
  and trailing commas only, the last of two equal keys wins, the line of
  each key and value, no recursion, a depth limit of 1 000, files of at
  most 10 MB; see `06a`), not with a library.
- The tool parses its arguments with its own code, because the help texts
  and the usage errors of `10a` are exact. It formats a date with its own
  code. It has no other library.
- **A new library** needs a licence of the allowed list, a reason that the
  code of ikarita cannot meet in a small file, and a line in this table.
  `cargo deny --workspace check` in CI refuses each other licence, each
  source that is not crates.io, and each library with an advisory
  ([The tests and the release](/spec/16b-tests-release.md)). A licence
  that is not in the list needs a decision of the owner.
- The Node.js packages of the share service: `wrangler` 4.173.1
  (`MIT OR Apache-2.0`), pinned in `share-service/package.json` and
  `package-lock.json`, with what it brings: `miniflare` (`MIT`),
  `workerd` (`Apache-2.0`) and `esbuild` (`MIT`). `worker-build` itself
  downloads `esbuild` and, when the computer has no `wasm-bindgen` of the
  version of `Cargo.lock`, `wasm-bindgen`, into the cache folder of the
  user; that is the build, not a test.
- **No library inside the page** (D91). The view has no outside script,
  no outside style and no package of npm. The Node.js packages of the
  repository (`wrangler`, Playwright) are tools of the tests and of the
  deployment; they are never in a page or in the binary.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D63, D65 | The allowed licences |
| D91 | The libraries (no library inside the page) |
| D229 | The libraries (the grammars of TypeScript and JavaScript) |
| D164 | deny.toml (the ignore of RUSTSEC-2026-0543 and the ban of `chrono`) |
| D166 | The libraries (`rustls-native-certs`, the provider `ring`) |

# Related

- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
