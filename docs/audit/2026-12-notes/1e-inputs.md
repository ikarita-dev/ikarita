---
type: Audit
title: "December 2026 audit, 1e: Inputs for the page measurements"
description: "The fixed public app revisions, the preparation of the 14 maps and the size of the saved pages."
tags: [ikarita, audit, performance]
---

# Preparation

Use the release-profile build at `50d43b17` (the binary of
[1a](1a-cli.md)). SHA-256 of the binary:
`18b9bd1b653eca69b6f3eff72846012c138a9c9257125a983035f4411e9478ea`.

For each app, make a local clone without hard links. Check out the given
HEAD, remove the remote and remove an existing `docs/ikarita/` from the
working folder. Use a new home folder with `CI=true` and the offline
tool settings of 1a. Run `ikarita map`, then
`ikarita open --out <file> --since HEAD~10` with the file outside the
clone. Do not run the app or install its dependencies.

Keep the saved page and the new `docs/ikarita/` outside the source
repositories. Check that each map file has the header of
[09a](../../spec/09a-committed-map.md) and that
the bundle has only the map files and the page, with no links or
executable files. Record the full SHA-256 of the page, a digest of the
page with only the generated `made` time replaced, a digest of the
snapshot without `made`, and a digest of the paths and bytes of all map
files. These records let a later run check the same input, including the
compared commit. The measurements use the original files.

All 14 final pages have the requested HEAD and compared commit,
`compared.case=since`, change data and `uncommitted=false`. This includes
the three private apps. The first Vaultwarden page had no change data:
its compared commit needs Rust 1.100.0. After that toolchain was installed
in the audit workspace, a new clone of the same input produced the
comparison. The SHA-256 of the map file tree was the same. The final
Vaultwarden page uses this second run.

# Public inputs

For each compared commit, follow the first parent ten times from the
given HEAD. Both object names are full names.

| Repository | HEAD | Compared commit |
| --- | --- | --- |
| dani-garcia/vaultwarden | `d0eb00028fce1b399513b56442b0fcbb8b090b8d` | `fa328d043ee10c5c792dd7e54b90d1ce0e0e3ff3` |
| go-gitea/gitea | `07a051fab061b47ae303f3aee9e3e9e98d8729ea` | `dbb18507c58171145f7a508fc46e1847206f1579` |
| umami-software/umami | `71b7be542490e6b7b342e4cf6873af592fbc1833` | `bd8c3439031b926faa3d07538a27edf439ca7388` |
| louislam/uptime-kuma | `fd85f261cc8704c6c0553747c4bc79caa5ac2fe6` | `bba990cf339b36fb055776bab9007eca70df0b43` |
| elk-zone/elk | `8b6ffc779891afa4282fd50545e90719a5e575b7` | `64e2c488532edb640fe7be846be2be4f16957c17` |
| huggingface/chat-ui | `9ade48c31be67fe65e209ddfe8fa7e49ebc84620` | `d516c6545984fde838a3868f2fdee107bb385488` |
| withastro/astro.build | `958d50e3bdc23602b9291c7281fb458088aa4cae` | `524ebdf772be5d15e0eedd399d24465a81c9c4df` |
| mastodon/mastodon | `6e98c3131289330628cf8bc138580be77dadb4f1` | `03aee50f88bef595ce138c4de30500cb3ddffd47` |
| miantiao-me/Sink | `e8253159576764036071d09a49cb9cb18ce319d8` | `9328fdb5e0ea00aba520157f87d5c1df7168323d` |
| LemmyNet/lemmy | `367901fb922ecde0a38dfafa8b8e3655feed2506` | `14f984ecafb4f899912b18afe63c35acb8de0471` |
| cloudflare/mcp-server-cloudflare | `a21972e219289337731a066befb5c66886b9ce7b` | `c1b64ebf7351f56b804ff36ad13e0a9eb1049f89` |

# Sizes and counts

The page holds the parts and relations of now and the levels for the
views. The map file count includes `README.md` and `.gitattributes`.
All 14 pages have 161 929 bytes of inline style and script, below the
180 000-byte limit. This is the sum of the three inline code blocks,
as in [1a](1a-page.md). All sizes in the table are bytes.

| App | Map files | Map bytes | Full page | Data and HTML | Parts | Relations | Levels |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vaultwarden | 76 | 188 819 | 438 126 | 276 197 | 74 | 353 | 11 |
| gitea | 627 | 2 446 283 | 4 656 954 | 4 495 025 | 625 | 4 572 | 18 |
| umami | 1 451 | 5 313 530 | 4 506 398 | 4 344 469 | 1 449 | 4 605 | 317 |
| uptime-kuma | 698 | 1 626 372 | 1 580 031 | 1 418 102 | 696 | 1 212 | 45 |
| elk | 454 | 741 311 | 614 050 | 452 121 | 452 | 123 | 85 |
| chat-ui | 921 | 3 023 498 | 3 112 414 | 2 950 485 | 919 | 2 898 | 183 |
| astro.build | 221 | 564 226 | 538 945 | 377 016 | 219 | 262 | 50 |
| mastodon | 2 559 | 10 816 541 | 9 536 678 | 9 374 749 | 2 557 | 8 369 | 363 |
| sink | 665 | 1 823 159 | 1 801 799 | 1 639 870 | 663 | 1 744 | 90 |
| lemmy | 530 | 1 828 310 | 3 422 168 | 3 260 239 | 528 | 4 419 | 118 |
| cf-mcp | 240 | 611 113 | 697 437 | 535 508 | 238 | 323 | 80 |

The 285 000-byte limit of [12g](../../spec/12g-page-grounds-tests.md)
applies to the data and HTML of
`example-fleet`. The values above give the size of each real input to
the browser measurements. Private app records stay in the private
report.
