<script setup lang="ts">
import { Button as Press } from "@ui-sdk/vue/button";
import { CircleHelp, ListChecks, PanelsTopLeft, Search } from "@lucide/vue";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import type { Host } from "./host";
import type { Field } from "./scene";

defineProps<{ host: Host; hints: readonly Field[] }>();
</script>

<template>
  <Button v-for="hint in hints" :key="hint.id" as-child variant="outline">
    <Press v-bind="host.control(hint)" :aria-label="String(hint.facts.description)">
      <Search v-if="hint.facts.key === '/'" data-icon="inline-start" />
      <CircleHelp v-if="hint.facts.key === '?'" data-icon="inline-start" />
      <ListChecks v-if="hint.facts.key === 'd'" data-icon="inline-start" />
      <PanelsTopLeft v-if="hint.facts.key === 'v'" data-icon="inline-start" />
      {{ hint.facts.description }}
      <Kbd v-if="hint.facts.key !== 'tab'">{{ hint.facts.key }}</Kbd>
    </Press>
  </Button>
</template>
