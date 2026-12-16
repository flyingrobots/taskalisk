import { createFrame, type Frame } from "../../dist/frame.js";
import type { HostAction } from "../../dist/scene.js";
import "./style.css";

export type Input = HostAction | { readonly value: string };

export function mount(target: HTMLElement, observation: Frame["observation"], emit?: (input: Input) => void) {
  let frame = createFrame(observation);
  return {
    get frame() { return frame; },
    render(next: Frame) { frame = next; },
    destroy() {},
  };
}
