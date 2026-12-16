<script setup lang="ts">
import { AppWindow, SquareTerminal } from "@lucide/vue"
import { Button as Press } from "@ui-sdk/vue/button"
import { Button } from "@/components/ui/button"
import { ButtonGroup } from "@/components/ui/button-group"

defineProps<{ mode: "web" | "tui" }>()
const emit = defineEmits<{ change: [mode: "web" | "tui"] }>()
const modes = [
  { value: "web", label: "Web", icon: AppWindow },
  { value: "tui", label: "TUI", icon: SquareTerminal },
] as const
</script>

<template>
  <ButtonGroup aria-label="Display mode">
    <Button v-for="entry in modes" :key="entry.value" as-child :variant="mode === entry.value ? 'default' : 'outline'">
      <Press type="button" :aria-pressed="mode === entry.value" @click="emit('change', entry.value)">
        <component :is="entry.icon" aria-hidden="true" />{{ entry.label }}
      </Press>
    </Button>
  </ButtonGroup>
</template>
