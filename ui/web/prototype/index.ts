import { createApp } from "vue";
import type { Frame } from "../../dist/frame.js";
import Explorer from "./Dual.vue";
import { Host, type Input } from "../src/host";
import "../src/components/workspace.css";
import "./components/indigo.css";

export type { Input };

export function mount(target: HTMLElement, observation: Frame["observation"], emit?: (input: Input) => void) {
  const host = new Host(target, observation, emit);
  const app = createApp(Explorer, { host });
  app.config.idPrefix = "explorer-" + host.id;
  app.mount(target);
  return {
    get frame() { return host.frame; },
    render(next: Frame) { host.render(next); },
    destroy() { host.destroy(); app.unmount(); },
  };
}
