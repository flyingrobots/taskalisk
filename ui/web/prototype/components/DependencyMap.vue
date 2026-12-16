<script setup lang="ts">
import { computed, nextTick, ref, useId, useTemplateRef, watch } from "vue"
import { useElementSize } from "@vueuse/core"
import { path } from "d3-path"
import { Maximize, Minus, Plus } from "@lucide/vue"
import { Button as Press } from "@ui-sdk/vue/button"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { ButtonGroup } from "@/components/ui/button-group"
import { Separator } from "@/components/ui/separator"
import { cardHeight, cardWidth, layout, route, type Edge, type Lane } from "./dependency-layout"

defineOptions({ inheritAttrs: false })
const props = defineProps<{
  lanes: readonly Lane[]
  edges: readonly Edge[]
  selected?: string | null
  highlighted?: readonly string[]
}>()
const viewport = useTemplateRef("viewport")
const { width, height } = useElementSize(viewport)
const uid = "map-" + useId()
const zoom = ref<number | null>(null)
const scale = computed(() => zoom.value ?? (width.value < 600 ? 1 : 0.9))
const columns = computed(() => Math.max(1, Math.floor((width.value / scale.value - 8) / 244)))
const graph = computed(() => layout(props.lanes, props.edges, columns.value))
const paths = computed(() => {
  const selected = props.selected
  const highlighted = new Set(props.highlighted)
  return graph.value.links.map(link => {
    const { from, to } = link
    const hot = selected === from.id || selected === to.id || (highlighted.has(from.id) && highlighted.has(to.id))
    const line = path()
    line.moveTo(from.x + cardWidth, from.y + cardHeight / 2)
    for (const c of route(link, hot ? 15 : 10)) line.bezierCurveTo(c.x1, c.y1, c.x2, c.y2, c.x, c.y)
    return { from: from.id, to: to.id, d: line.toString(), hot }
  }).sort((a, b) => Number(a.hot) - Number(b.hot))
})
const percent = computed(() => Math.round(100 * scale.value))

async function reveal(id = props.selected, center = false) {
  await nextTick()
  const host = viewport.value
  const point = graph.value.points.find(p => p.id === id)
  if (!host || !point) return
  const k = scale.value
  const x = point.x * k
  const y = point.y * k
  const right = x + cardWidth * k
  const bottom = y + cardHeight * k
  if (center || x < host.scrollLeft + 8 || right > host.scrollLeft + host.clientWidth - 8)
    host.scrollLeft = (x + right - host.clientWidth) / 2
  if (center || y < host.scrollTop + 8 || bottom > host.scrollTop + host.clientHeight - 56)
    host.scrollTop = (y + bottom - host.clientHeight + 48) / 2
}

function magnify(delta: number) {
  zoom.value = delta === 0 ? 1 : Math.max(0.2, Math.min(2, (percent.value + delta) / 100))
  void reveal()
}

async function fit() {
  const host = viewport.value
  if (!host) return
  const { width, height } = graph.value
  zoom.value = Math.max(0.2, Math.min(1, (host.clientWidth - 2) / width, (host.clientHeight - 44) / height))
  await nextTick()
  host.scrollTo(0, 0)
}

watch([() => props.selected, graph, width, height], () => void reveal(), { flush: "post" })
defineExpose({ reveal, fit, magnify, percent, viewport })
</script>

<template>
  <div class="relative size-full min-h-0 min-w-0 bg-muted/30">
    <div ref="viewport" v-bind="$attrs" class="absolute inset-0 overflow-auto overscroll-contain">
      <div
        class="relative min-h-full min-w-full"
        :style="{ width: graph.width + 'px', height: graph.height + 'px', zoom: scale }"
      >
        <svg class="pointer-events-none absolute inset-0 size-full" aria-hidden="true">
          <defs>
            <pattern :id="uid + '-dots'" patternUnits="userSpaceOnUse" width="20" height="20">
              <circle cx="10" cy="10" r="0.9" class="fill-muted-foreground/30" />
            </pattern>
            <marker
              v-for="size in [10, 15]" :id="uid + '-' + size" :key="size"
              viewBox="0 -5 10 10" refX="0" refY="0" orient="auto" markerUnits="userSpaceOnUse"
              :markerWidth="size" :markerHeight="size"
            >
              <path d="M0,-5L10,0L0,5Z" :class="size === 15 ? 'fill-primary' : 'fill-muted-foreground'" />
            </marker>
          </defs>
          <rect width="100%" height="100%" :fill="'url(#' + uid + '-dots)'" />
          <path
            v-for="edge in paths" :key="JSON.stringify([edge.from, edge.to])"
            :data-from="edge.from" :data-to="edge.to" :d="edge.d" fill="none"
            :class="edge.hot ? 'stroke-primary' : 'stroke-muted-foreground opacity-75'"
            :stroke-width="edge.hot ? 2.75 : 1.7"
            :marker-end="'url(#' + uid + '-' + (edge.hot ? 15 : 10) + ')'"
          />
        </svg>
        <div
          v-for="(group, i) in graph.headers" :key="group.id" class="absolute left-7 right-7 flex h-11 items-center gap-3"
          :style="{ top: group.y + 'px' }"
        >
          <span class="font-mono text-sm font-semibold text-primary">{{ String(i + 1).padStart(2, '0') }}</span>
          <h2 class="truncate text-xl font-bold tracking-tight" :title="group.label">{{ group.label }}</h2>
          <Badge variant="secondary" class="rounded-md font-mono">{{ group.count }}</Badge>
          <Separator class="min-w-6 flex-1" />
        </div>
        <div
          v-for="point in graph.points" :key="point.id" :data-map-item="point.id" class="absolute"
          :style="{ left: point.x + 'px', top: point.y + 'px', width: cardWidth + 'px', height: cardHeight + 'px' }"
        >
          <slot name="node" :id="point.id" />
        </div>
        <slot v-if="!graph.points.length" name="empty" />
      </div>
    </div>
    <ButtonGroup aria-label="Graph zoom" class="absolute bottom-5 left-5 rounded-lg bg-background shadow-md">
      <Button as-child variant="outline" size="icon-sm">
        <Press type="button" aria-label="Zoom out" :disabled="percent <= 20" @click="magnify(-10)"><Minus /></Press>
      </Button>
      <Button as-child variant="outline" size="sm" class="min-w-14 tabular-nums">
        <Press type="button" aria-label="Reset zoom" @click="magnify(0)">{{ percent }}%</Press>
      </Button>
      <Button as-child variant="outline" size="icon-sm">
        <Press type="button" aria-label="Zoom in" :disabled="percent >= 200" @click="magnify(10)"><Plus /></Press>
      </Button>
      <Button as-child variant="outline" size="icon-sm">
        <Press type="button" aria-label="Fit graph" @click="fit"><Maximize /></Press>
      </Button>
    </ButtonGroup>
  </div>
</template>
