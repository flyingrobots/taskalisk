import type { BijouBlockArtifact, UiSceneIr } from "@flyingrobots/bijou";
import type { Frame, Step } from "./frame.js";

export interface ExplorerScene {
  readonly block: BijouBlockArtifact;
  readonly scene: UiSceneIr;
  readonly sceneHash: string;
}

export interface HostAction {
  readonly sceneHash: string;
  readonly actionId: string;
  readonly targetNodeId: string;
}

export type SceneStep = Omit<Step, "diagnostic"> & {
  readonly diagnostic: Step["diagnostic"] | "stale-action" | "undeclared-action";
};

export function projectScene(frame: Frame): ExplorerScene {
  throw new Error("Explorer scene projection not implemented");
}

export function dispatchAction(frame: Frame, request: HostAction): SceneStep {
  throw new Error("Explorer scene action dispatch not implemented");
}
