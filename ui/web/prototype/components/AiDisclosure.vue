<script setup lang="ts">
import { computed } from "vue"
import {
  Popover,
  PopoverClose,
  PopoverContent,
  PopoverDescription,
  PopoverTitle,
  PopoverTrigger,
} from "@ui-sdk/vue/popover"
import { ArrowRight, ArrowUpRight, Bot, FileText, X } from "@lucide/vue"
import { badgeVariants } from "@/components/ui/badge"
import { buttonVariants } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"

export interface AiEvidence {
  readonly id: string
  readonly label: string
  readonly href?: string
}

export interface AiBadgeProps {
  readonly dark?: boolean
  readonly claims?: readonly { claim: string; sources: readonly AiEvidence[] }[]
  readonly subject: string
  readonly provenance: string
  readonly explanation: string
  readonly evidence: readonly AiEvidence[]
  readonly nextAction?: string
  readonly marker?: "robot" | "icon-only" | "text"
}

function evidenceLink(href: string | undefined): string | undefined {
  if (!href) return
  try {
    const url = new URL(href)
    if (url.protocol !== "https:" && url.protocol !== "http:") return
    if (url.username || url.password) return
    return url.href
  } catch {
    return
  }
}

const triggerStyle = badgeVariants({
  variant: "default",
  class:
    "min-h-7 min-w-7 cursor-pointer hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
})
const closeStyle = buttonVariants({ variant: "ghost", size: "icon-sm" })

// Mount outside the parent card so its :has() layout does not react to this card’s slots.
const container = globalThis.document?.body ?? null
const props = withDefaults(defineProps<AiBadgeProps>(), { marker: "robot" })
const sources = computed(() =>
  props.evidence.map(({ id, label, href }) => ({ id, label, href: evidenceLink(href) })),
)
</script>

<template>
  <Popover open-on-hover :delay="200" :close-delay="200">
    <PopoverTrigger type="button" :class="triggerStyle" :aria-label="'AI details for ' + subject">
      <template v-if="marker === 'text'">[AI]</template>
      <template v-else>
        <Bot aria-hidden="true" />
        <template v-if="marker !== 'icon-only'">AI</template>
      </template>
    </PopoverTrigger>
    <PopoverContent
      :class="{ dark }"
      :container="container"
      :side-offset="8"
      class="w-88 max-w-[calc(100vw-2rem)] max-h-[min(80dvh,var(--available-height,80dvh))] overflow-y-auto rounded-xl bg-popover p-0 text-start text-popover-foreground shadow-lg ring-1 ring-border [overflow-wrap:anywhere]"
    >
      <Card>
        <CardHeader class="grid-cols-[minmax(0,1fr)_auto]">
          <CardTitle class="flex items-start gap-2">
            <Bot aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
            <PopoverTitle>{{ subject }}</PopoverTitle>
          </CardTitle>
          <CardDescription> Provenance · {{ provenance.trim() || "Unknown" }} </CardDescription>
          <div class="col-start-2 row-start-1 self-start">
            <PopoverClose type="button" :class="closeStyle" aria-label="Close AI details">
              <X aria-hidden="true" />
            </PopoverClose>
          </div>
        </CardHeader>
        <CardContent class="grid gap-4">
          <div class="grid gap-1">
            <h3 class="font-medium">Explanation</h3>
            <PopoverDescription class="whitespace-pre-line">{{
              explanation.trim() || "No explanation supplied."
            }}</PopoverDescription>
          </div>
          <div class="grid gap-2">
            <h3 class="font-medium">Recommendation evidence</h3>
            <ul v-if="sources.length" class="grid gap-2">
              <li v-for="source in sources" :key="source.id" class="flex items-start gap-2">
                <FileText aria-hidden="true" class="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                <a
                  v-if="source.href"
                  :href="source.href"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="text-primary underline underline-offset-4"
                >
                  {{ source.label }}<ArrowUpRight aria-hidden="true" class="ms-1 inline size-3" />
                  <span class="sr-only"> (opens in a new tab)</span>
                </a>
                <span v-else>{{ source.label }}</span>
              </li>
            </ul>
            <CardDescription v-else>No evidence supplied.</CardDescription>
          </div>
          <div v-if="claims?.length" class="grid gap-2">
            <h3 class="font-medium">Claim sources</h3>
            <div v-for="(entry, index) in claims" :key="index" class="grid gap-1">
              <p>{{ entry.claim }}</p>
              <template v-for="source in entry.sources" :key="source.id">
                <a
                  v-if="evidenceLink(source.href)" :href="evidenceLink(source.href)"
                  target="_blank" rel="noopener noreferrer" class="text-primary underline underline-offset-4"
                >{{ source.label }}<ArrowUpRight aria-hidden="true" class="ms-1 inline size-3" /></a>
                <span v-else>{{ source.label }}</span>
              </template>
              <CardDescription v-if="!entry.sources.length">No source supplied for this claim.</CardDescription>
            </div>
          </div>
        </CardContent>
        <CardFooter class="items-start gap-2">
          <ArrowRight aria-hidden="true" class="mt-0.5 size-4 shrink-0 rtl:rotate-180" />
          <div class="grid gap-1">
            <h3 class="font-medium">Next action</h3>
            <p>{{ nextAction?.trim() || "No action suggested." }}</p>
          </div>
        </CardFooter>
      </Card>
    </PopoverContent>
  </Popover>
</template>
