---
type: Audit
title: "December 2026 audit, 1d — Supply chain and release"
description: "Results of the dependency check and the review of the CI and release controls."
tags: [ikarita, audit, supply-chain, release, controls]
---

# Scope and result

The base is `development` at `50d43b17` (`0.1.0-alpha.16`). This
item follows the [control plan](1a-control-plan.md) and checks the
controls in [16b](../../spec/16b-tests-release.md),
[16d](../../spec/16d-libraries.md) and D158, D164, D166. These
controls help protect the tool and the pages that a person uses to
understand their app. The available checks passed. There is no new
finding from these checks.

# Dependencies

The lead ran `cargo deny --workspace check` with cargo-deny 0.22.3 and
the RustSec advisory database at commit
[`29d9e4e844651b31bd6068413007e75158cdb6e4`](https://github.com/RustSec/advisory-db/tree/29d9e4e844651b31bd6068413007e75158cdb6e4) on 2026-12-22 (UTC).
The result was `advisories ok, bans ok, licenses ok, sources ok`.
There were five warnings for two versions of a crate (foldhash,
getrandom, hashbrown, syn and windows-sys).

- `deny.toml` specifies all targets, all features, the eight allowed
  licences, no other registry and no git source. The workspace check
  includes the share service and xtask. The policy fails on advisories
  for vulnerabilities, unmaintained crates and unsound crates, with
  warnings for yanked versions.
- The one advisory exception is RUSTSEC-2026-0543 (D164). The ban of
  `chrono` has one permitted wrapper, `worker`. The lead ran
  `cargo tree --offline --workspace --all-features --target all --locked --invert chrono`.
  The tree has only this path: chrono 0.4.46, worker 0.9.0,
  ikarita-share-service 0.1.0-alpha.16. The exception is due for review
  at each update of worker.
- D166 specifies the system root certificates and the rustls provider.
  The manifest selects rustls-native-certs and the ring feature.
  The function `tls` in `src/sharing/client.rs` uses both and has
  the permitted local allowance for the deprecation warning.
  D181 permits the two OFL-1.1 fonts of the site. Their licence files
  are in `share-service/site/fonts/`, and the Rust licence list has
  no OFL-1.1 exception.
- The committed lock files have these entries:

| File | Entries | Source and checksum fields |
| --- | ---: | --- |
| `Cargo.lock` | 199 (15 local, 184 external) | All 184 external entries use crates.io and have a 64-digit hexadecimal checksum. |
| `share-service/package-lock.json` | 136 dependencies | All use the npm registry and have a SHA-512 integrity field. |
| `tests/browser/package-lock.json` | 3 dependencies | All use the npm registry and have a SHA-512 integrity field. |

The two npm manifests agree with their lock files (Wrangler 4.173.1 and
Playwright 1.66.0). The workflows use `npm ci`, `--locked` for their direct Cargo
build, test and package commands, and `worker-build` with version
0.9.0 and `--locked` on its installation. The CI job of git 2.31
checks the SHA-256 checksum of its source archive. The Go and Node.js
versions are in their version files. The Rust channel is `stable`,
as specified. The Rust 1.89 build and its `ikarita check` on Linux
x86-64 passed (454 files). The phase 1 report records the separate
baseline results of `cargo xtask ci`, which includes the published-package
build check.

# The CI of the repository

`.github/workflows/ci.yml` has eight jobs, each with a time limit of
30 minutes and permission `contents: read`. Each of the eight
checkout steps sets `persist-credentials: false`. The workflow runs
on a push to main or development and on a pull request. It has no
`pull_request_target` or `workflow_run` trigger, and no release
environment.

The expressions from GitHub in the map and view jobs go to inputs of an
action or to environment variables of steps. The review of both
workflow files found zero GitHub expressions in the text of a `run`
step. These controls agree with the secure use guidance of GitHub.
[GitHub secure use reference](https://docs.github.com/en/actions/reference/security/secure-use).

The `view` job compares the files of each released view with its
tag and checks that a view is never removed (D84). The lead compared
the 15 folders of versions alpha.2 through alpha.16 with their
respective tags. Each matched, including the check for untracked
files.

# The release

`.github/workflows/release.yml` runs on a push of a tag `v*` or
by hand. It starts with empty permissions. `check-tag.sh` checks
the tag against the package version, applies the published host
pattern to the service input and checks the view of that version.
`ci-passed.sh` checks for a successful push CI run at the checked-out
commit in the publishing repository. The scripts are a documented
control. Their release execution is outside this check.

The review of the jobs agrees with the order and permissions in 16b.
Each job has a time limit of 30 minutes, and all four checkout steps
set `persist-credentials: false`.

| Job | Needs | Permissions | Environment |
| --- | --- | --- | --- |
| prepare | | contents: read, actions: read | |
| build | prepare | contents: read | |
| seal | prepare, build | contents: read, id-token: write, attestations: write | |
| service | prepare, seal | contents: read | release |
| crates | prepare, service | contents: read, id-token: write | release |
| binaries | prepare, crates | contents: write | |

The service job builds the Worker before the deploy step, which gets
the deployment credential through a step environment variable. The
service input and the configuration variables go through environment
variables. The deploy step quotes the shell variables that supply
arguments to wrangler. The service job checks the served view and the
site before the crates job can publish. The design requires owner
approval for the two jobs with environment `release`.

The crates job in a fork runs a locked dry run. In the publishing
repository it checks that all 13 crates have an entry in the sparse
index. It then uses the pinned Trusted Publishing action and passes
its temporary token to the publish step. This action gets a token by
OIDC and revokes it at the end of its job. The design in D158 and 16b
specifies the trusted repository, workflow and release environment of
each crate.
[README of the pinned crates.io action](https://github.com/rust-lang/crates-io-auth-action/blob/3268eb413133e2960fa4ae0e963ca76380c54cd9/README.md).

The build matrix makes four archives of smoke-tested binaries. The
seal job checks their count, writes `SHA256SUMS` and makes a
build provenance attestation for the four archives listed in the
checksum file.
It saves the attestation bundle. The last job checks the checksums
before it publishes the archives, the checksum file and the bundle.
The [README](../../../README.md) gives both the checksum and
attestation verification commands to the person who installs a binary.
[GitHub documentation of attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations).

# Action pins

All 28 uses of actions in the two workflows (15 in CI and 13 in
release) have a full 40-character commit hash. The lead used
`git ls-remote --tags` on each official action repository with the
tag and its peeled tag ref (`refs/tags/<tag>^{}`). Each hash matched
the tag in the comment on 2026-12-22 (UTC).

| Action | Tag | Result |
| --- | --- | --- |
| actions/attest-build-provenance | [v4.2.2](https://github.com/actions/attest-build-provenance/tree/v4.2.2) | Match |
| actions/cache | [v6.1.0](https://github.com/actions/cache/tree/v6.1.0) | Match |
| actions/checkout | [v7.0.1](https://github.com/actions/checkout/tree/v7.0.1) | Match |
| actions/download-artifact | [v8.0.2](https://github.com/actions/download-artifact/tree/v8.0.2) | Match |
| actions/setup-go | [v7.1.0](https://github.com/actions/setup-go/tree/v7.1.0) | Match |
| actions/setup-node | [v7.2.0](https://github.com/actions/setup-node/tree/v7.2.0) | Match |
| actions/upload-artifact | [v7.0.2](https://github.com/actions/upload-artifact/tree/v7.0.2) | Match |
| rust-lang/crates-io-auth-action | [v1.0.6](https://github.com/rust-lang/crates-io-auth-action/tree/v1.0.6) | Match |
| taiki-e/install-action | [v2.91.1](https://github.com/taiki-e/install-action/tree/v2.91.1) | Match |

# Limits of the checks

The review covers the repository configuration and the existing
dependency checks. The lock file check confirms the presence of the
checksum fields. The advisory check covers the Rust workspace and the
database at the recorded commit. The npm dependencies, external build
tools, runner images and code inside the external actions are outside
that advisory check. The pinned tags identify the direct action
dependencies.

The actual settings of protected refs, GitHub environments and
trusted publishers on crates.io were outside the checks. The execution
of a release, deployment, the use of publication credentials and
verification of downloaded release archives and attestations were
also outside the checks. The review confirms the workflow rules for
these operations in the checked-in files.
