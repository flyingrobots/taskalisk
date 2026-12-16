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
          @compositionstart="composing = true"
          @compositionend="composing = false"
          @update:model-value="value => host.edit(screen.sceneHash, String(value))"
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
            <Kbd v-if="row.facts.key">{{ row.facts.key }}</Kbd>
            {{ row.facts.key ? row.label.split(" · ").slice(1).join(" · ") : row.label.replace(/^> /, "") }}
          </CardContent>
        </template>
      </CardContent>
      <DialogFooter>
        <Keys :host :hints="screen.hints" />
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
