import type { ReadStream, WriteStream } from "node:tty";
import type { CaptureFiles } from "./files.js";

export interface TerminalIO {
  readonly input: ReadStream;
  readonly output: WriteStream;
  readonly term: string | undefined;
}

export async function openTerminal(files: CaptureFiles, io?: TerminalIO): Promise<void> {}
