---
title: Explorer observation reader
summary: Open a saved Taskalisk plan and its matching graph or diagnostic inventory offline.
type: reference
visibility: public
created: 2026-12-16T04:02:00-08:00
---

# Explorer observation reader

Use [`TaskaliskPort.read()`](src/observation.ts) to open one immutable snapshot of a captured plan. [`FileTaskalisk`](src/files.ts) accepts local `File` or `Blob` values. It reads no paths from the capture and makes no GitHub requests. Rust supplies the dependency graph, rankings and batch.

## Open a fixture

Run the following commands in `ui/` with Node.js 22 or later and npm. The initial install needs the npm registry or a populated cache. The build imports the [repository’s Taskalisk schemas](../skills/taskalisk/schemas/), so keep this directory inside the checkout.

```sh
npm ci --ignore-scripts
npm run typecheck
npm test
```

_Listing 1. Install the locked dependencies and compile the reader. The [file tests](test/files.test.mjs) exercise complete and rejected captures offline. The [error sequence tests](test/error-sequences.test.mjs) check the receipt size threshold._

After the build, run this example in the same directory.

```sh
node --input-type=module <<'JS'
import { readFile } from "node:fs/promises";
import { FileTaskalisk } from "./dist/files.js";

const file = async (name) => new Blob([await readFile("test/fixtures/" + name)]);
const port = new FileTaskalisk({
  repository: "o/r",
  plan: await file("root.jsonl"),
  graph: await file("root.dag.json"),
});
const snapshot = await port.read();
console.log(JSON.stringify({ kind: snapshot.kind, scope: snapshot.scope, roots: snapshot.roots }));
JS
```

_Listing 2. Load the rooted fixture. The output is `{"kind":"graph","scope":"rooted","roots":["o/r#1"]}`. Tasks outside that root’s dependency closure can be absent._

## Capture files

Supply the expected `repository` as `owner/repo`, the complete UTF-8 stdout of a single [ordinary plan](../docs/topics/output/README.md) as `plan`, and exactly one companion file. Preserve the JSON Lines bytes, including the final newline. Keep stderr separate.

| Companion | Required evidence | Snapshot |
| --- | --- | --- |
| `graph` | Exit status 0, a compiled successful plan, all five artifact records and the exact `dag.json` bytes | `graph` retains roots, observed nodes, declared and reduced edges, waves, frontier, batch and metrics. Missing node fields stay `null`. |
| `inventory` | Exit status 2, a repository-wide structural failure with supporting findings and a [matching open issue inventory](test/fixtures/failed.inventory.json) | `diagnostics` contains open issues, errors and findings. It withholds graph data, scheduling, advice and simulations even if the failed plan contains a batch. |

_Table 1. The companion must match the plan outcome. Only the graph case can have `scope: "rooted"`._

Both variants retain the run ID, plan artifact hash and completion time in Unix milliseconds. A graph’s `state` is its observed display state. For example, a task with `status: "open"` can appear as `state: "blocked"`. Treat all strings as text. Untrusted blockers keep the compiler’s placeholder. Inventory entries for untrusted issues expose neither title nor milestone.

### Inventory format

The inventory is a private Explorer input supplied by the capture host. Bind it to the failed stdout with `repository`, `run` and `planSha256` (lowercase hexadecimal SHA-256 of the original stdout bytes). Set `totalCount` to the independent open issue count and include every page in `issues`. Each row has a unique positive integer `number`, `state: "OPEN"`, a `title`, a nullable `milestone` object with a `title`, and a UTC `updatedAt` string such as `2026-12-10T12:00:00Z`. An update later than the start of the plan invalidates the pair.

The reader checks known open and closed issues against the inventory. An issue with a task-writing warning must be present. A parent closed as `not_planned` must be absent. Trusted titles must match when the plan recorded them. Offline bundles omit titles, so the inventory can supply them. A cycle or unresolved reference can prevent Rust from listing unaffected tasks. In that case, completeness for those tasks depends on the capture host’s count and pagination. Matching hashes establish consistency between local files. They cannot authenticate the producer or establish current GitHub state.

## Refusals

A malformed, truncated, mixed or stale capture rejects `read()` with `InvalidObservation` before returning any data. Capture the plan and its companion again together. A valid empty plan produces an empty graph.

The reader accepts `parley.run.bootstrap` 1.1.1, `parley.end` 1.0.0 and `taskalisk.dag` 1.0.0. The [schema imports](src/schema.ts) list accepted result versions, including plan 1.0.0 through 1.3.0. Use plain JSON Lines without optional rendering or alias records. The reader checks receipt paths and sequence numbers, including the mandatory input record and one receipt-only sidecar after each result or error larger than 65,536 UTF-8 bytes excluding the newline. For failed runs the reader reconstructs the size of each structural error from the findings. Two oversized errors consume two extra sequence numbers. An unexplained gap, including one caused by a receipt-only redaction between results, prevents verification. Each frontier priority must match its score total. The dispatch batch can use a different priority.

The supported structural errors are `frontmatter.invalid`, `graph.cycle` and `graph.unresolved_prerequisites`. A rooted failure, lookup failure or missing inventory cannot establish a repository-wide diagnostic snapshot.
