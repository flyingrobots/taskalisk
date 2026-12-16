import type { Observation, TaskaliskPort } from "./observation.js";

export type CaptureFiles = {
  readonly repository: string;
  readonly plan: Blob;
} & (
  | { readonly graph: Blob; readonly inventory?: never }
  | { readonly inventory: Blob; readonly graph?: never }
);

export class FileTaskalisk implements TaskaliskPort {
  constructor(_files: CaptureFiles) {}

  async read(): Promise<Observation> {
    throw new Error("not implemented");
  }
}
