import { lowerBijouBlockToUiScene } from "@flyingrobots/bijou";
import type {
  BijouBlockArtifact,
  UiSceneBrowserLowering,
  UiSceneIr,
  UiSceneParityComparison,
  UiSceneReceipt,
  UiSceneSurfaceLowering,
} from "@flyingrobots/bijou";

export interface Proof {
  readonly terminal: UiSceneSurfaceLowering;
  readonly browser: UiSceneBrowserLowering;
  readonly report: {
    readonly source: Pick<BijouBlockArtifact, "id" | "artifactVersion" | "sourceName" | "sourceHash">;
    readonly sceneId: string;
    readonly sceneHash: string;
    readonly terminal: UiSceneReceipt;
    readonly browser: UiSceneReceipt;
    readonly parity: UiSceneParityComparison;
  };
}

export function bindTargets(block: BijouBlockArtifact): UiSceneIr {
  return lowerBijouBlockToUiScene(block);
}

export function prove(block: BijouBlockArtifact, scene: UiSceneIr): Proof {
  throw new Error("Explorer target comparison not implemented");
}
