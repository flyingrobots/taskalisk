<script setup lang="ts">
import { ChevronDown, ChevronRight } from "@lucide/vue";
import { Button } from "@/components/ui/button";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import type { Field } from "./scene";

defineProps<{ row: Field }>();
</script>

<template>
  <Collapsible v-slot="{ open }">
    <CollapsibleTrigger as-child>
      <Button variant="ghost" size="sm" class="px-1 text-muted-foreground">
        <ChevronDown v-if="open" /><ChevronRight v-else />Compiler details
      </Button>
    </CollapsibleTrigger>
    <CollapsibleContent class="rounded-md bg-muted p-3 font-mono text-sm whitespace-normal wrap-anywhere">
      {{ row.label.replace(/^> /, "") }}
    </CollapsibleContent>
  </Collapsible>
</template>
