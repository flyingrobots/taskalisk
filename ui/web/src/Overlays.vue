<script setup lang="ts">
import { computed, ref } from "vue";
import { Button as Press } from "@ui-sdk/vue/button";
import { Button } from "@/components/ui/button";
import { CardContent } from "@/components/ui/card";
import {
  Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Kbd } from "@/components/ui/kbd";
import type { Host } from "./host";
import Keys from "./Keys.vue";

const { host, dark } = defineProps<{ host: Host; dark: boolean }>();
const screen = host.screen;
const composing = ref(false);
const query = computed(() => screen.value.fields.get("query"));
const titles = { palette: "Palette", help: "Help", diagnostics: "Diagnostics" };
const descriptions = {
  palette: "Enter a query or choose a captured issue.",
  help: "Shortcuts for the layer underneath Help.",
  diagnostics: "Choose a finding to reveal its issue. Findings outside the capture are read-only.",
};

function dismiss() {
  if (!composing.value) host.dispatch(screen.value.shortcuts.get("escape")?.request);
}

function escape(event: KeyboardEvent) {
  if (event.defaultPrevented) return;
  event.preventDefault();
  if (!event.isComposing && event.keyCode !== 229) dismiss();
}

function input(event: Event) {
  const field = event.currentTarget;
  if (!(field instanceof HTMLInputElement) || composing.value || (event instanceof InputEvent && event.isComposing)) return;
  // The frame can advance before Vue patches the field. Read its displayed binding synchronously.
  host.edit(field.dataset.sceneHash ?? "", field.value);
  if (field.value !== screen.value.query) field.value = screen.value.query;
}
</script>

<template>
  <Dialog :open="!!screen.layer" @update:open="open => !open && dismiss()">
    <DialogContent
      v-if="screen.layer"
      :class="{ dark }"
      :data-explorer-popup="host.id"
      :data-bijou-node-id="screen.layer"
      :show-close-button="false"
      @open-auto-focus.prevent
      @close-auto-focus.prevent
      @escape-key-down="escape"
    >
      <DialogHeader>
        <DialogTitle>{{ titles[screen.layer] }}</DialogTitle>
        <DialogDescription>{{ descriptions[screen.layer] }}</DialogDescription>
        <Input
          v-if="query"
          v-bind="query.attrs"
          aria-label="Find an issue"
          placeholder="Find an issue…"
          autocomplete="off"
          :model-value="screen.query"
          :data-scene-hash="screen.sceneHash"
          @compositionstart="composing = true"
          @compositionend.capture="composing = false"
          @input.capture="input"
        />
      </DialogHeader>
      <CardContent class="entries">
        <template v-for="row in screen.overlay" :key="row.id">
          <Button v-if="row.request" as-child variant="outline">
            <Press
              v-bind="host.control(row)"
              :aria-current="row.facts.current === true ? 'true' : undefined"
            >{{ row.label.replace(/^> /, "") }}</Press>
          </Button>
          <CardContent
            v-else-if="row.id !== 'query'"
            v-bind="row.attrs"
            :aria-current="row.facts.current === true ? 'true' : undefined"
            tabindex="-1"
          >
            <template v-if="row.facts.key === 'tab'">
              <Kbd>Tab</Kbd> Move focus between controls. Use the {{ row.facts.description }} button to change panes.
            </template>
            <template v-else>
              <Kbd v-if="row.facts.key">{{ row.facts.key }}</Kbd>
              {{ row.facts.key ? row.label.split(" · ").slice(1).join(" · ") : row.label.replace(/^> /, "") }}
            </template>
          </CardContent>
        </template>
      </CardContent>
      <DialogFooter>
        <Keys :host :hints="screen.hints" />
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
