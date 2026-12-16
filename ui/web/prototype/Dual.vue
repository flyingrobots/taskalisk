<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { Button as Press } from "@ui-sdk/vue/button";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card, CardTitle, CardHeader, CardFooter } from "@/components/ui/card";
import { Kbd } from "@/components/ui/kbd";
import HostSwitch from "./components/HostSwitch.vue";
import TerminalView from "./components/TerminalView.vue";
import { TerminalExplorer } from "../../dist/terminal.js";
import Explorer from "./Spatial.vue";
import type { Host } from "../src/host";

const { host } = defineProps<{ host: Host }>();
const mode = ref<"web" | "tui">("web");
const theme = ref<"System" | "Light" | "Dark">("System");
const dark = ref(false);
const terminal = ref<InstanceType<typeof TerminalView>>();
const screen = ref("");
let tui: TerminalExplorer | undefined;
let queue = Promise.resolve();
const shortcuts = computed(() => {
  const layer = host.screen.value.layer;
  const paging = [["pageup", "Page up"], ["pagedown", "Page down"]] as const;
  if (layer === "help") return [...paging, ["escape", "Back"]] as const;
  if (layer === "palette" || layer === "diagnostics") return [
    ["up", "Previous"], ["down", "Next"], ["enter", "Choose"], ...paging, ["escape", "Back"],
  ] as const;
  return [
  ["j", "Down"], ["k", "Up"], ["tab", "Pane"], ["d", "Diagnostics"], ["?", "Help"],
  ["e", "Explore"], ["c", "Critical path"], ["p", "Plan"], ...paging,
  ] as const;
});

function change(target: "web" | "tui") {
  if (mode.value === target) return;
  if (target === "tui") {
    dark.value = !!host.target.querySelector(".dark");
    tui = new TerminalExplorer(host.frame, 90, 24);
    screen.value = tui.screen.text;
    mode.value = target;
  } else {
    const previous = tui;
    void queue.then(async () => {
      if (!previous || tui !== previous) return;
      tui = undefined;
      mode.value = "web";
      await nextTick();
      const popup = host.popup;
      if (popup) (popup.querySelector<HTMLElement>("input, [aria-current=true]") ?? popup).focus();
      else host.target.querySelector<HTMLElement>("[data-bijou-node-id^='issue:'][aria-pressed=true], [data-explorer-board] [aria-pressed=true]")?.focus();
    });
  }
}

function resize(columns: number, rows: number) {
  if (!tui) return;
  tui.resize(columns, rows);
  screen.value = tui.screen.text;
}

function apply(operation: (current: TerminalExplorer) => Promise<unknown>) {
  const current = tui;
  queue = queue.then(async () => {
    if (!current || current !== tui) return;
    await operation(current);
    if (current !== tui) return;
    host.render(current.frame);
    screen.value = current.screen.text;
    terminal.value?.focus();
  });
}

function cell(x: number, y: number) {
  const hit = tui?.screen.targets.find(t => t.y === y && x >= t.x && x < t.x + t.width);
  if (hit) apply(current => current.activate(hit));
}
function send(key: string) { apply(current => current.press(key)); }
function input(event: KeyboardEvent) {
  if (event.isComposing || event.altKey || event.metaKey || event.defaultPrevented) return;
  if (event.key === "Tab") {
    if (!event.shiftKey && !event.ctrlKey) { event.preventDefault(); send("tab"); }
    return;
  }
  const key = event.key;
  if (event.ctrlKey) {
    if (key === "d" || key === "c" && !window.getSelection()?.toString()) {
      event.preventDefault();
      change("web");
    }
    return;
  }
  const name = key.length === 1 ? key : key.replace(/^Arrow/, "").toLowerCase();
  if (key.length !== 1 && !["up","down","left","right","enter","escape","backspace","home","end","pageup","pagedown"].includes(name)) return;
  event.preventDefault();
  if (key === "q" && tui?.frame.overlays.at(-1)?.kind !== "palette") change("web");
  else send(name);
}
</script>

<template>
  <Explorer v-if="mode === 'web'" v-model:theme="theme" :host>
    <template #mode>
      <HostSwitch :mode @change="change" />
    </template>
  </Explorer>
  <Card v-else class="flex h-dvh flex-col gap-3 rounded-none border-0 bg-background p-3 text-foreground sm:p-5" :class="{dark}">
    <CardHeader class="flex flex-wrap items-center gap-3 px-0">
      <CardTitle class="mr-auto text-lg">{{ host.frame.observation.repository }}</CardTitle>
      <Badge variant="secondary">Bijou terminal</Badge>
      <HostSwitch :mode @change="change" />
    </CardHeader>
    <TerminalView ref="terminal" label="Taskalisk terminal" :text="screen" @resize="resize" @input="input" @cell="cell" />
    <CardFooter class="flex flex-wrap gap-1 px-0">
      <Button v-for="[key, label] in shortcuts" :key as-child size="sm" variant="ghost">
        <Press type="button" @click="send(key)">{{ label }} <Kbd>{{ key }}</Kbd></Press>
      </Button>
      <Button as-child size="sm" variant="outline" class="ml-auto">
        <Press type="button" @click="change('web')">Return to Web <Kbd v-if="host.screen.value.layer !== 'palette'">q</Kbd></Press>
      </Button>
    </CardFooter>
  </Card>
</template>
