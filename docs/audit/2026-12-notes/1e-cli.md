---
type: Audit
title: "December 2026 audit, 1e: CLI time and memory on real apps"
description: "Release build measurements of first and repeat maps on 11 public apps and three private apps."
tags: [ikarita, audit, performance]
---

# Method and inputs

The measurements use the release build and the method of [1a](1a-cli.md).
The build of `development` at `50d43b17` gives version
`0.1.0-alpha.16` and has SHA-256
`18b9bd1b653eca69b6f3eff72846012c138a9c9257125a983035f4411e9478ea`.
The computer is the Linux x86-64 computer of 1a with eight logical CPUs.
The one-minute load average before the run was 4.77. The file cache was
not cleared.

For each app, use five separate copies. In each copy, run `ikarita map`
and repeat this command with no code change. The copies start without
map files and use `CI=true` and the offline settings of 1a. No app
dependencies were installed and no app was run. The times include the
complete map command. The times exclude the clone and file checks.

The links give the exact input commits. The input size is the number
of paths that Git tracks at the commit (`git ls-files -z`). This count
includes paths that do not contain code. The stack column gives the
main stack of each app and shows the range of stacks in the test.

| App and input commit | Main stack | Tracked paths |
| --- | --- | ---: |
| [vaultwarden](https://github.com/dani-garcia/vaultwarden/commit/d0eb00028fce1b399513b56442b0fcbb8b090b8d) | Rust | 666 |
| [gitea](https://github.com/go-gitea/gitea/commit/07a051fab061b47ae303f3aee9e3e9e98d8729ea) | Go | 6,863 |
| [umami](https://github.com/umami-software/umami/commit/71b7be542490e6b7b342e4cf6873af592fbc1833) | TypeScript / Next.js | 2,204 |
| [uptime-kuma](https://github.com/louislam/uptime-kuma/commit/fd85f261cc8704c6c0553747c4bc79caa5ac2fe6) | JavaScript | 981 |
| [elk](https://github.com/elk-zone/elk/commit/8b6ffc779891afa4282fd50545e90719a5e575b7) | Vue / Nuxt | 576 |
| [chat-ui](https://github.com/huggingface/chat-ui/commit/9ade48c31be67fe65e209ddfe8fa7e49ebc84620) | Svelte / SvelteKit | 1,242 |
| [astro.build](https://github.com/withastro/astro.build/commit/958d50e3bdc23602b9291c7281fb458088aa4cae) | Astro | 11,157 |
| [mastodon](https://github.com/mastodon/mastodon/commit/6e98c3131289330628cf8bc138580be77dadb4f1) | Ruby / Rails | 10,164 |
| [sink](https://github.com/miantiao-me/Sink/commit/e8253159576764036071d09a49cb9cb18ce319d8) | Cloudflare Workers | 850 |
| [lemmy](https://github.com/LemmyNet/lemmy/commit/367901fb922ecde0a38dfafa8b8e3655feed2506) | Rust | 1,497 |
| [cf-mcp](https://github.com/cloudflare/mcp-server-cloudflare/commit/a21972e219289337731a066befb5c66886b9ce7b) | Cloudflare Workers | 468 |

# Results

Each time and RSS cell gives the median of five runs and the minimum
and maximum in parentheses. Times are in seconds. RSS is the peak
resident set size from Linux `wait4`, in KiB (1 KiB = 1,024 bytes).
It can include the peak RSS of a waited child process. It does not give
the sum of the RSS of processes that run at the same time. Map files
and bytes are the count of regular files in `docs/ikarita/` and the sum
of their lengths. These counts were the same in all ten runs of each
public app.

| App | First time (s) | Repeat time (s) | First RSS (KiB) | Repeat RSS (KiB) | Map files | Map bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| vaultwarden | 0.2145 (0.1991–0.2262) | 0.2077 (0.1915–0.2358) | 18,916 (18,636–18,956) | 18,896 (18,864–19,096) | 76 | 188,819 |
| gitea | 2.9575 (2.9159–3.0908) | 2.9942 (2.9579–3.0861) | 39,332 (38,020–40,076) | 35,792 (35,400–35,956) | 627 | 2,446,283 |
| umami | 0.8339 (0.8035–0.8383) | 0.8096 (0.7809–0.8302) | 37,564 (37,316–37,828) | 38,604 (38,436–38,644) | 1,451 | 5,313,530 |
| uptime-kuma | 0.3466 (0.3418–0.3804) | 0.3319 (0.3203–0.3397) | 20,732 (20,732–20,732) | 20,732 (20,732–20,732) | 698 | 1,626,372 |
| elk | 0.1659 (0.1608–0.1712) | 0.1559 (0.1507–0.1914) | 21,100 (20,732–21,100) | 21,100 (20,732–21,100) | 454 | 741,311 |
| chat-ui | 0.6679 (0.6584–0.7073) | 0.6691 (0.6427–0.6947) | 26,024 (25,880–26,316) | 26,532 (26,436–26,704) | 921 | 3,023,498 |
| astro.build | 0.4091 (0.3979–0.4445) | 0.4157 (0.3793–0.4247) | 21,100 (21,100–21,100) | 21,100 (21,100–21,100) | 221 | 564,226 |
| mastodon | 1.0456 (1.0225–1.1059) | 0.9259 (0.9219–0.9914) | 74,196 (74,136–74,448) | 75,364 (75,156–75,664) | 2,559 | 10,816,541 |
| sink | 0.5155 (0.4956–0.5509) | 0.5280 (0.5192–0.5376) | 22,428 (22,428–22,428) | 22,428 (22,428–22,428) | 665 | 1,823,159 |
| lemmy | 0.4297 (0.4078–0.4954) | 0.4065 (0.3851–0.4301) | 32,172 (32,032–32,284) | 29,832 (28,028–30,216) | 530 | 1,828,310 |
| cf-mcp | 0.1303 (0.1241–0.1468) | 0.1301 (0.1196–0.1503) | 22,428 (22,428–22,428) | 22,428 (22,428–22,428) | 240 | 611,113 |

All 110 public commands ended with exit 0. Each of the 55 repeat
runs had the same map paths, SHA-256 hashes and file modification
times as its first run. The three private apps also completed all 30
commands with exit 0. All their 15 repeat runs gave the same map
paths, hashes and file modification times as their first runs.

# Observations and limits

- Gitea had the longest median time for each type of run, about 3
  seconds. Its largest measured time was 3.091 seconds.
- Mastodon had the largest map (2,559 files and 10,816,541 bytes)
  and the largest peak RSS (75,664 KiB, about 74 MiB) of the public runs.
- The repeat run was faster in 37 of the 55 public pairs. The repeat
  median was lower for seven apps. The largest median decrease was
  approximately 11 percent, for Mastodon. The repeat medians were
  between 88.6 and 102.4 percent of their app's first median. The repeat
  maps left the files unchanged and still took much of the time of the
  first maps.

A count of tracked paths does not measure the number, size or complexity
of code files that the tool reads. Different readers, Git operations,
output sizes, the operating system load and its warm file cache can all
change the results. The times give a reference on this computer, with
these revisions and offline settings. They do not measure an app with
its dependencies installed, code changes between maps, or the HTML page.
The time limits of [1a](1a-cli.md) apply to the specified test trees and
commands. These measurements of real apps give no proof of a failure
of those limits. For a later change to CLI performance, measure the
same inputs with the same method and the changed release build.
