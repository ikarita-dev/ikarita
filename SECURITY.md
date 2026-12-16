---
type: Security Policy
title: ikarita security policy
description: "How to report a vulnerability in ikarita privately: where, what to include, what is in scope, and which version is supported. ikarita is an alpha."
tags: [ikarita, security]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T09:57:02+09:00" }
---

# Security policy

## Report a vulnerability

Report a vulnerability privately. Do not open a public issue, and do not
write it in a public discussion or pull request.

Use the private report of GitHub: in the tab **Security** of the
repository, click **Report a vulnerability**, or go to
<https://github.com/ikarita-dev/ikarita/security/advisories/new>.

## What to include

- What the problem is, and what an attacker can do with it.
- The version of ikarita (`ikarita --version`), the operating system,
  and the version of git.
- The steps that show the problem, with the smallest repository, file or
  command that you can give.
- What you expected, and what happened.

A link of a shared map holds the key of the map after `#`. Never put the
complete link of a share in a public place. If the report needs a share,
give only the part before `#`, or make a new share with no private code.

## Scope

- The tool `ikarita`: the commands, the readers, the git hooks and the
  merge driver that it installs, and the files that it writes.
- The lock of a share: the encryption of a snapshot and the key in the
  link.
- The share service in `share-service/`, also the service of the project
  at `https://ikarita.dev`.
- The release files: the packages on crates.io, and the binaries and the
  checksums of a GitHub release.

## Supported versions

ikarita is an alpha. Only the latest release gets fixes.
