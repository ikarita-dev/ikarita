---
type: Spec
title: "ikarita v0 spec — freshness: replacing a commit"
description: "Specifies how the hook replaces HEAD with a tree (D120, D160): the identities and the message copied from the commit object, the signature again with the same key, the check that the new commit differs only in its tree and its signature, the reflog message for an undo, and the git calls whose output the tool reads."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T19:12:30+09:00" }
---

This file specifies the replacement of `HEAD` with a tree `T`. The steps
`post-merge` and `post-commit` of
[Freshness: the hooks](/spec/11a-freshness-hooks.md) use it after a
local merge, one `git cherry-pick` or one `git revert` (D120). The new
commit is the old commit plus the new map: it differs from the old
commit only in its tree and its signature (D160). When that is not
possible, the hook replaces nothing and prints `commit-not-replaced`; the
commit stays as git made it, with the old map, so no commit is lost.

# Replacing HEAD with a tree

The tool uses plumbing, so that no other hook runs and the message stays
the same byte for byte:

1. `O` = `git rev-parse HEAD`. When `T` equals `git rev-parse HEAD^{tree}`,
   stop: the map is already right.
2. Read `git cat-file commit HEAD`. When it has a header other than
   `tree`, `parent`, `author`, `committer` or `gpgsig…` (`commit-tree`
   drops it, for example `encoding` or `mergetag`), stop with
   `commit-not-replaced`, reason `it has a <name> header` (`an` before a
   vowel). The message is the bytes after the first empty line.
3. Take the author and the committer from the `author` and `committer`
   lines of that commit object (D160), never from `git log`. Split each
   line as git does: the name up to ` <`, the e-mail up to the last `>`,
   then `<seconds> <zone>`. The bytes stay as they are. When a line does
   not have this form, stop with `commit-not-replaced`, reason
   `its author or committer cannot be copied exactly`.
4. Read the signature ("The signature"). When its key is not known, stop
   with `commit-not-replaced` and the reason of that table.
5. Run `git commit-tree <T> -p <parent>… -F <message file> <sign>`, with
   the parents of `git rev-parse HEAD^@` in their order, `<sign>` from
   "The signature", and `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`,
   `GIT_AUTHOR_DATE`, `GIT_COMMITTER_NAME`, `GIT_COMMITTER_EMAIL` and
   `GIT_COMMITTER_DATE` from step 3 (each date as `@<seconds> <zone>`).
   `N` = its output.
6. Check `N` with `git cat-file commit <N>`. Without its `tree` header
   and its `gpgsig…` headers, it must be byte for byte `O` without
   them; its signature must have the key of `O` ("The signature"). Else
   stop with `commit-not-replaced`: reason
   `its author or committer cannot be copied exactly`, or
   `it is signed with a key that is not the default key`. `HEAD` does
   not change; `N` is an object that nothing names, and git removes it
   later. Example: git writes a name that is not UTF-8 as UTF-8 when the
   commit has no `encoding` header, so such a commit is not replaced.
7. `git update-ref -m "<message>" HEAD <N> <O>`, with the message of
   "The undo". The old value makes the change safe against a second
   process.
   Note: after this step `HEAD@{1}` is `O`, not the commit before the
   merge or the pick. To undo, a person resets to `ORIG_HEAD` (after a
   merge) or, right after the replacement, to `HEAD@{2}` ("The undo").
8. Print to standard error the note `commit-replaced` (D120):
   `ikarita: the map was added to the commit <short O>; it is now <short N>.`

The commit was made in this run and exists in no other place, so the
replacement changes no shared history. No other hook saw it: in
`post-commit` and `post-merge` the hook script runs ikarita before the
kept hook of the repository ([Freshness: the setup](/spec/11b-freshness-setup.md),
"The order"), so a note, a tag or a push of the kept hook is of the
replaced commit `N`.

# The committer

The new commit has the committer name, e-mail and date of `O`, as it has
its author (D160). So it differs from `O` only in its tree and its
signature. The result does not depend on how long the map takes, and the
hook needs no identity of its own: the variables of step 5 win over the
setting, `git -c` and the variables that git gives the hook.

# The signature

The signature is the value of the first `gpgsig…` header of `O`. The tool
reads only its bytes and checks nothing, so it needs no setting for the
check of signatures. The armor line gives the kind:

| `O` has | `<sign>` | `N` must have |
| --- | --- | --- |
| no signature | `--no-gpg-sign`, so that `commit.gpgSign` does not sign it | no signature |
| OpenPGP (`-----BEGIN PGP SIGNATURE-----`) | `-S<key>!`: `<key>` is the issuer fingerprint (subpacket 33), else the issuer key ID (subpacket 16, or the key ID of version 3), in upper-case hexadecimal; `!` makes gpg use exactly that key or subkey | the same issuer: the same fingerprint when both name one, else the same key ID |
| SSH (`-----BEGIN SSH SIGNATURE-----`) | `-S`: the default key; git cannot sign with the key of a signature | the same public key in its `SSHSIG` data |
| another kind (for example X.509) | none: stop at step 4, reason `it has a signature that is not OpenPGP or SSH` | — |
| OpenPGP or SSH bytes that the tool cannot read | none: stop at step 4, reason `its signature cannot be read` | — |

When `N` has another key, the reason is
`it is signed with a key that is not the default key`. A commit signed
again with another key would show as not verified on a host that knows
only the first key, with no warning. Not replacing is the safe choice:
no commit is lost, the warning names the commit, and the guard of the CI
job finds the old map (D68).

# The git calls whose output the tool reads

No `log.*` setting may change a result of the tool. With
`log.showSignature=true`, `git log` and `git reflog` write the check of
the signature before the formatted line. So the identities come from
`git cat-file commit` (step 3), and the subject `R` of
[Freshness: the hooks](/spec/11a-freshness-hooks.md) comes from
`git reflog -1 --no-show-signature --format=%gs HEAD`. A new call of
`git log`, `git reflog` or `git show` whose output the tool reads gets
`--no-show-signature` too.

# The undo

After a replacement, `HEAD@{1}` is `O`, the commit that git made with
the old map, not the commit before the merge or the pick. So
`git reset --hard HEAD@{1}` does not undo the merge or the pick. The
message of step 7 names both commits:

```text
ikarita: add the map to the commit <O>; to undo the commit, reset to <P>
```

`<O>` and `<P>` are the first 12 characters of `O` and of its first
parent `P`. `P` is the commit before the merge, the cherry-pick or the
revert; right after the replacement it is also `HEAD@{2}`, and after a
merge `ORIG_HEAD`. A commit with no parent gives the message up to
`<O>`.

The same advice is in the help of `hook` ([The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)),
in the crate README and in the skill ([The skill](/spec/15-skill.md)):
to undo a merge, a cherry-pick or a revert that ikarita replaced, reset
to `ORIG_HEAD` (after a merge) or, right after the replacement, to
`HEAD@{2}`; never to `HEAD@{1}`. A single cherry-pick or revert sets no
`ORIG_HEAD`, and a later commit or reset moves `HEAD@{2}`; the reflog
message always names `P` (audit of M2, finding 11).

# Tests

The tests run the real git in a temporary repository with a fixed
author and committer and `user.useConfigOnly=true` (16b): the author and
the committer with fixed dates are copied (a committer other than the
one of the hook); a name that is not UTF-8 and an author line with no
date stop the replacement; the reflog message after a merge and after a
root commit; a fake gpg that gives a fixed OpenPGP signature for each
key (a commit signed with a key that is not the default key is signed
again with it; `commit.gpgSign` does not sign an unsigned commit; a
signature that cannot be read and an X.509 signature stop the
replacement); and SSH keys that `ssh-keygen` makes in the test folder,
with `log.showSignature=true`: a signed merge and a signed cherry-pick
keep their author and their key, and a merge signed with the second key
is not replaced. The SSH tests skip with no `ssh-keygen`, or with git
before 2.34, which cannot sign with SSH.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D120 | The whole file |
| D160 | Replacing HEAD with a tree (steps 3, 5 and 6); The committer |
| D68 | The signature |

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The tests, the CI and the release](/spec/16b-tests-release.md)
