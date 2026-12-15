# Production repository cutover to taskalisk/taskalisk

This page records the owner-authorized production transfer of `flyingrobots/taskalisk` to `taskalisk/taskalisk` under stage 5 of [ADR 0016](../../adr/0016-transparent-repository-moves.md) (`taskalisk/taskalisk#214`). On 2026-12-15 (UTC), the repository moved with numeric GitHub repository ID `1450491487` preserved, its alias-intact graph matched the pre-move baseline, its `345` modeled issues were rewritten to `taskalisk/taskalisk#N` after an offline preflight gate, and its alias-retired and ordinary live evaluations preserved the same graph digest (`23ad1e139b0f5321d08b22340e9617945860f29f054ae849b9f64af351e61fc8`). Every command ran with the `taskalisk` release binary built from `main` at commit `44b6547da5d202f6bc4d45467efb4b0c0ee93fd3` following the [rehearsal procedure](repository-move-rehearsal.md) and the [alias retirement procedure](retiring-repository-aliases.md).

## Enrolled repositories

Two repositories participated in the compiled backlog during the cutover: the moved home repository and one unmoved cross-owner peer reached through open prerequisite edges. Table 1 records the numeric GitHub repository IDs captured before the transfer and verified at every subsequent checkpoint.

| Historical name | Canonical name | GitHub repository ID | Role in graph | Total issues audited |
| --- | --- | --- | --- | --- |
| `flyingrobots/taskalisk` | `taskalisk/taskalisk` | `1450491487` | Home repository (transferred) | `348` (`345` modeled, `3` closed without historical `.` references) |
| `flyingrobots/baker-street` | `flyingrobots/baker-street` | `1442170411` | Reached peer repository (unmoved) | `21` (`0` historical `.` references to `flyingrobots/taskalisk`) |

_Table 1. Repositories reached from the `taskalisk/taskalisk` backlog and their immutable numeric GitHub repository IDs._

Both repository identities remained bound to their baseline numeric IDs throughout transfer, frontmatter rewrite, and alias retirement.

## Verification timeline

The cutover followed the mandatory order of `taskalisk/taskalisk#214`: pre-move identity and baseline capture first, transfer and alias-intact verification second, offline rewrite preflight and frontmatter rewrite third, and alias-retired plus normal planning verification fourth. Table 2 summarizes each Parley run, its observed verdict, and its retained output digests.

| Stage | Parley run ID | Command purpose | Observed outcome | Retained artifact SHA-256 |
| --- | --- | --- | --- | --- |
| 1 | `01M9VNTP637MEHQ25PJA2YPGFV` | Pre-move `plan --repo . --capture-bundle` and `doctor --repository-moves` | `176` open nodes, `76` merged prerequisites, `150` frontier/batch items; both repositories `unchanged`, `discovery_complete: true` | `bundle.json`: `e9aef4e4cee20f4918c91a845e57e67330c556c6da2ebeb8c68d35a338c75468`; `repository-baseline.jsonl`: `c278f346b7b9359258be1e79fb840a1118da8e9456653a301106fcc0f5b8c08f` |
| 2 | `01M9VNWN9R9A9VNWTSTRFHM800` | Pre-move `plan --alias-settings settings-baseline.json --capture-bundle` | Alias-profile baseline compiled with `0` alias approvals and offline bundle/record replay exit `0` | `settings-baseline.json`: `aa42a1695e196e8245d1df43cd2a416f3beacd320df8b5bd4a31d43a09909dba`; `baseline.json`: `f76f338aa90005ac9b6e74930a35e7d2a7bcf8717af5c9df83a98b9a5dc12d04`; `baseline-evaluation.json`: `5d042368acbcf3d21d7e081811f0869319f96f166336b97e6ebb98f8f6574fed` |
| 3–5 | `01M9VP28RDRBVVNVT0BFA0TXAX` | GitHub transfer to `taskalisk/taskalisk`, edit-count check, and `doctor --repository-moves --repository-baseline` | `flyingrobots/taskalisk` → `taskalisk/taskalisk` reported `verified_move` (`1450491487`); `flyingrobots/baker-street` reported `unchanged` (`1442170411`); per-issue edit-count digests unchanged (`77a128d1...` across `348` home issues, `98d6ed5c...` across `21` peer issues) | `repositories-after-move.jsonl`: `9fb4a14d36635eb8ca9f5bc05303b6a38b2ee755ca78cb4aea297a76c5d7bb8d` |
| 6–7 | `01M9VP37AWRCH7T42938EKPRWA` | Post-move alias-intact `plan --alias-settings settings-candidate.json --check-alias-destination taskalisk/taskalisk#10 --capture-bundle` | Destination `verdict: verified` (`repository_id: 1450491487`, `launch_authorized: false`); offline bundle and evaluation replays exit `0` | `settings-candidate.json`: `ef5a66f09294385dbb2716c77e5dfc4bbeef422caa911466e48d8626958db9dc`; `candidate.json`: `b108d92d10e52cb5567f9fc709b6f5e7b228e3d0deeddaf0513fed09156124bd`; `candidate-evaluation.json`: `106f826b893118a29424ea5951376c8f2eeb84e289437fd7a8a776f70b360444`; `destination.json`: `da0cec8e0d0a388e903848ba8660628d94009cf58e3468384437e9b54aff2a26` |
| 8 | `01M9VP63W6QTYXEFPQF21P9M3S` | Pre-move vs. post-move `compare-repo-moves` | `baseline_projection: complete`, `candidate_projection: complete`, `changed_fields: []`, `graph.verdict: equivalent`, graph SHA-256 `23ad1e139b0f5321d08b22340e9617945860f29f054ae849b9f64af351e61fc8` | `execution-scope.json`: `60ea073a76af2b62565a9038197f94f0c9f00e674dd3e0e9c8b7bfdb22bdf991`; `comparison.json`: `f805d1585b514ed82b7a70d04d92831b6a11eb08cb105120ff899a7c44ccfc8b` |
| 10 | `01M9VP6Q39AGZXGJWS1WDRVCEK` | Offline `compare-repo-moves --rewrite-preflight` against `candidate.json` and `settings-after-rewrite.json` | `verdict: ready`, `rewrite_may_proceed: true`, `comparison_would_accept: true`, `historical_references: 523`, `canonical_references: 0` | `settings-after-rewrite.json`: `1c8a5f7dc7f3fc0571ecfa4a080703db68ba864e00b0d5a1124eadd6028d3bcb`; `rewrite-preflight.json`: `af65ad542a6e638bc70b6387c6c9a98c918abfe0bba09cdce071fc7446d20d83` |
| 11 | `01M9W5TNJQKPJA3WRTX92DPZVZ`, `01M9W5XXMZH6XEJ8W4FN2APD3Z` | Frontmatter rewrite (`345` modeled issues, `628` `.id`/`.blocked_by`/`.children` references), live capture, destination check, `compare-repo-moves` against `candidate.json`, and offline replays | Destination `verdict: verified` (`1450491487`); `graph.verdict: equivalent`, `changed_fields: []`, graph SHA-256 `23ad1e139b0f5321d08b22340e9617945860f29f054ae849b9f64af351e61fc8` | `after-rewrite.json`: `0adcb057aee45ffea88edf97095cb1a425d9fbf7381885db353fc6bc09c016d8`; `after-rewrite-evaluation.json`: `70771a3c3ea372f9b05620110fd8075cc5ae1f23ceb05cd89c71ec75437aec29`; `destination-after-rewrite.json`: `6232ac45914cbfd0c195b98f8d107f5d4570fa5d1fd0b630311b739a5af96007`; `comparison-after-rewrite.json`: `733d5f83e55d8b7ae506bb313012095e72b613c47ae279ca641b9f5334547b9c` |
| 12 | `01M9W5YG7W7FX884W0472GJYDP`, `01M9W613BB7S2ZJHBVV1PRJP7A` | Alias-retired capture (`approvals: []`, canonical enrolment `1450491487`, retained ordering anchor `"1450491487": "flyingrobots/taskalisk"`), destination check, `compare-repo-moves` against `candidate.json`, and offline replays | Destination `verdict: verified` (`1450491487`); `graph.verdict: equivalent`, `changed_fields: []`, graph SHA-256 `23ad1e139b0f5321d08b22340e9617945860f29f054ae849b9f64af351e61fc8` | `settings-alias-retired.json`: `1f3ae7a7484de514b9895a794770a770c76d9229703f7861902c656230af5e5b`; `retired.json`: `7bc169cf8b55a7c2552c1158e68cc3230ee20b0ee2d0a6ee6ea27cf32ce498cc`; `retired-evaluation.json`: `24a9b8733303b0af2e021a60808d2cf7ce283406afce34ca6c043d54746f9ccb`; `destination-retired.json`: `7fbce7b417402496aa91fca78e2ee989d497e93512d1f360d0eedd7fb7ecfb21`; `comparison-retired.json`: `d2250002de9373e4ee75f7fb5dc82687b70cdf170e1c8f3a48e2134769ff302d` |
| 13 | `01M9W62Q5Q1YTT79V7XEZ94H8C`, `01M9W63DT8558637HFK1VW8B0T` | Ordinary non-alias `plan --repo . --trust-owner flyingrobots --capture-bundle` and `doctor --bundle` | Exit `0` on both commands, `0` `issue.untrusted` findings, `176` open nodes, `150` frontier/batch items | `normal-bundle.json`: `a58a76ad68cd1c42d628d29c2dc9ef484987974c5783014b2a1a09d7385a058f` |

_Table 2. Production cutover checkpoints, Parley run IDs, verdicts, and SHA-256 digests across transfer, frontmatter rewrite, and alias retirement._

Every comparison across the pre-move baseline, post-move alias-intact capture, post-rewrite capture, and alias-retired capture produced identical complete projections (`changed_fields: []`) and the same canonical graph SHA-256 (`23ad1e139b0f5321d08b22340e9617945860f29f054ae849b9f64af351e61fc8`).

## Frontmatter rewrite scope

The frontmatter rewrite touched only `.id`, `.blocked_by`, and `.children` entries inside the top fenced `yaml` block of modeled issues in `taskalisk/taskalisk` whose author and entire edit history belonged to `flyingrobots`. Prose outside the frontmatter block, free-form non-`.` keys, and all `21` issues in `flyingrobots/baker-street` remained byte-for-byte unchanged (`523` historical references in the open-and-reached graph reported by `--rewrite-preflight`, and `628` total historical `.` references across all `345` open and closed modeled issues). Three closed unreached issues in `taskalisk/taskalisk` (`#140` without frontmatter, and `#382` and `#384` without `.id` or historical edges) carried zero historical `.` references and required no edit.

## Cross-owner planning scope after the move

Moving the home repository from `flyingrobots/taskalisk` to `taskalisk/taskalisk` placed existing prerequisites in `flyingrobots/baker-street` (such as `taskalisk/taskalisk#523` blocked by `flyingrobots/baker-street#46`) across a GitHub owner boundary. Under threat-model control C2, ordinary live planning defaults its trusted repository scope to the home owner (`taskalisk`) alone and refuses cross-owner edges unless `--trust-owner flyingrobots` or `--trust-repo flyingrobots/baker-street` is supplied, as Listing 1 shows.

```sh
taskalisk plan --repo . --trust-owner flyingrobots --capture-bundle
taskalisk doctor --bundle .parley/receipts/<run>/bundle.json
```

_Listing 1. Ordinary live planning and bundle validation at `taskalisk/taskalisk` while cross-owner prerequisites under `flyingrobots` remain open._

Passing `--trust-owner flyingrobots` (or `--trust-repo flyingrobots/baker-street`) admits the peer repository explicitly without relaxing trust verification of issue authors or body editors.
