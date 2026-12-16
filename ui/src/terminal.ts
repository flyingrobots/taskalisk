import { createSurface, type Surface } from "@flyingrobots/bijou";
import type { Frame } from "./frame.js";
import type { HostAction, SceneStep } from "./scene.js";

export interface TerminalTarget extends HostAction {
  readonly x: number;
  readonly y: number;
  readonly width: number;
}

export interface TerminalScreen {
  readonly surface: Surface;
  readonly targets: readonly TerminalTarget[];
  readonly text: string;
  readonly transcript: string;
}

export class TerminalExplorer {
  readonly screen: TerminalScreen = { surface: createSurface(1, 1), targets: [], text: "", transcript: "" };

  constructor(readonly frame: Frame, columns: number, rows: number) {}

  resize(columns: number, rows: number): void {}

  async press(key: string): Promise<SceneStep> {
    return { frame: this.frame, commands: [], route: null, diagnostic: null, effect: null };
  }

  async activate(request: HostAction): Promise<SceneStep> {
    return { frame: this.frame, commands: [], route: null, diagnostic: null, effect: null };
  }
}
