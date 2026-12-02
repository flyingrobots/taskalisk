# Baker Street decision

**READY for the scoped batching change at `9be781a11bbc072d5bb282bb81d26b8217183605`.** Base and merge base were `f351caa838a48a56068612aed0406288277d070c`. The fresh independent repair check covered the exact head after a sealed blind pass. The earlier head required repairs for two history capture failures.

- A GraphQL error linked to a known alias now withholds that history and preserves valid siblings from the same page. An ambiguous error still refuses every pending alias. Earlier completed observations survive either case.
- The shared history reader checks body equality across pages and refuses a mixed snapshot. The fresh edit path still rereads before the write. Author admission still occurs before requesting any body.
- Exact-head verification passed 609 workspace tests with 13 ignored network or environment cases. The independent checker passed 51 forge tests, 34 edit tests, and eight CLI/capture probes. The probes exercise partial responses, missing or unknown aliases, pagination, body drift, transferred references and author admission.

## Live acceptance measurement

The same live Taskalisk backlog was compiled with capture enabled and Mermaid output disabled. The before build matched the main tree. The after build was the repaired head. Both exited zero with identical normalized result lines, the same 61 observed issue records and digests, 13 open nodes, 10 frontier tasks, and artifact hash `7a7b4bbee435fe607a37893ed97454c2c84437081b65c129d83219abb3735bea`.

| Run | Wall time | Discovery interval |
| --- | ---: | ---: |
| Before, `01M8W7ZBY26H3XRS2HK26G0N9Q` | 63.885 s | 63.307 s |
| After, `01M8W81AWVCNC2EB6ZR0MZ04AC` | 8.704 s | 8.226 s |

Discovery time is measured from the branch-inventory event to the observation-summary event. It includes the network and processing between those events. This before-and-after pair measures this repository and network session. Failure probes used the checked-in GitHub fixture and controlled GraphQL replies.
