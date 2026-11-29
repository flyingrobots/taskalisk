# Council packet: rounds 2 and 3

This directory holds the supporting record for rounds 2 and 3 of the decisions about milestone and ROADMAP views. It was imported on 2026-11-28 from a packet that an outside assistant produced from revision 3 of the Decisions Request. The rulings are in the [ledger](../decisions-ledger.md), the [adopted contract](../decision-rulings.md) and ADRs 0008 to 0013 one directory up.

## Contents

| Path | What it is | Imported as |
| --- | --- | --- |
| `counsel/` | Six responses from three reviewers, rounds 2 and 3 | Verbatim |
| [round-3-proposal.md](round-3-proposal.md) | The revised proposal that round 3 reviewed | Verbatim |
| `evidence/` | Pinned reads of `docs/views.md` and `AGENTS.md`, and snapshots of PR 147, PR 148 and school#75 | Verbatim, less one file |
| [evidence-manifest.json](evidence-manifest.json) | Sizes and SHA-256 digests of the packet's sources | Verbatim |
| `records/` | Decisions, actions and dispositions as JSON, and the packet's content manifest | Verbatim |
| [validation-report.md](validation-report.md) | The packet's own document checks and their limits | Verbatim |
| `related/` | Two records for other repositories, with provisional ADR numbers | Links rewritten |

_Table 1. The imported packet. Verbatim files keep the relative links of the packet's layout, so some of those links do not resolve here. The `../source/` links in `counsel/round-2-c.md` are the main case: they name the frozen packet sources, which are this repository's files at commit `9522dbd`. They are left unresolved on purpose, because pointing them at the live files would cite text counsel did not review._

## What the import changed

The import itself changed only the layout, and four differences from the packet follow from that. Later commits then added the owner's ratification to the records in `related/`, and ratification, done actions and corrections to the documents one directory up.

1. **Links.** The ledger, the request, the adopted contract, ADRs 0008 to 0013 and the two records in `related/` had their relative links rewritten for this layout. Their digests therefore differ from `records/content-manifest.json`.
2. **Sources.** The packet's `source/` directory and `source-packet.txt` were left out. They were compared byte for byte with this repository at commit `9522dbd` and are identical to it, so the commit is the source.
3. **One withheld file.** `evidence/agents-2-snapshot.json` is a copy of an issue in a private repository, and this repository is public. It is listed in the manifest and is not here.
4. **The packet's README.** This file replaces it.

The provisional records in `related/` belong to their own repositories. They stay here until their ADR numbers are checked there.
