import { diagnostics } from "./diagnostics.js";
import { graphObservation } from "./graph.js";
import type { Observation, TaskaliskPort } from "./observation.js";
import { readRun } from "./run.js";
import { check, decode } from "./validation.js";

export { InvalidObservation } from "./validation.js";

export interface PlanningFiles {
  readonly neighborhoods?: readonly Blob[];
  readonly guide?: Blob;
}

export type CaptureFiles = {
  readonly repository: string;
  readonly plan: Blob;
  readonly planning?: PlanningFiles;
} & (
  | { readonly graph: Blob; readonly inventory?: never }
  | { readonly inventory: Blob; readonly graph?: never }
);

function freeze<T>(value: T): T {
  if (value !== null && typeof value === "object") {
    for (const child of Object.values(value)) freeze(child);
    Object.freeze(value);
  }
  return value;
}

export class FileTaskalisk implements TaskaliskPort {
  readonly #files: CaptureFiles;

  constructor(files: CaptureFiles) {
    this.#files = files;
  }

  async read(): Promise<Observation> {
    const { repository, plan, graph, inventory } = this.#files;
    check(typeof repository === "string" && plan instanceof Blob, "Expected a repository and a plan file");
    const bytes = await plan.arrayBuffer();
    const run = readRun(decode(bytes), repository);
    if (run.plan.ok) {
      check(graph instanceof Blob && inventory === undefined, "Supply only the matching DAG");
      return freeze(await graphObservation(run, await graph.arrayBuffer()));
    }
    check(inventory instanceof Blob && graph === undefined, "Supply only the matching inventory");
    return freeze(await diagnostics(run, bytes, await inventory.arrayBuffer()));
  }
}
